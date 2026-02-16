use anyhow::{anyhow, Result};
use borsh::BorshDeserialize;
use chrono::{DateTime, Utc};
use futures::future::FutureExt;
use solana_account_decoder::UiDataSliceConfig;
use solana_client::rpc_filter::RpcFilterType;
use solana_sdk::pubkey::Pubkey;
use solana_stake_interface::state::StakeStateV2;
use std::str::FromStr;
use std::time::Duration;

use crate::{models::StakeReward, rpc_client::SolanaRpcClient, stake_type::ParsedStakeAccount};

const MAX_RETRIES: u32 = 3;
const RETRY_DELAY_MS: u64 = 2000;

pub struct StakeProcessor;

impl StakeProcessor {
    pub async fn process_stake_rewards(
        &self,
        rpc_client: &SolanaRpcClient,
        epoch: u64,
        epoch_end_time: DateTime<Utc>,
    ) -> Result<Vec<StakeReward>> {
        log::info!("Processing stake rewards for epoch {}...", epoch);

        // 1. Get all stake accounts
        let stake_accounts = self.get_stake_accounts(rpc_client).await?;

        // 2. Get inflation rewards for these accounts
        let rewards = self.get_inflation_rewards(rpc_client, &stake_accounts, epoch).await?;

        // 3. Convert to our model
        let mut stake_rewards = Vec::new();

        for (stake_account, reward_info) in rewards {
            if let Some((pre_balance, post_balance, reward_amount)) = reward_info {
                if let Some(delegation) = stake_account.get_delegation() {
                    let reward = StakeReward {
                        epoch,
                        stake_account: stake_account.pubkey.clone(),
                        validator_pubkey: delegation
                            .voter_pubkey
                            .to_bytes()
                            .iter()
                            .map(|b| format!("{:02x}", b))
                            .collect(),
                        pre_balance,
                        post_balance,
                        reward_amount: reward_amount as i64,
                        apy_estimate: self.calculate_apy_estimate(reward_amount, pre_balance),
                        withdrawer: "".to_string(), // We'd need to parse meta for this
                        stake_authority: "".to_string(),
                        activation_epoch: delegation.activation_epoch,
                        deactivation_epoch: delegation.deactivation_epoch,
                        calculated_at: Utc::now(),
                        epoch_end_time,
                    };
                    stake_rewards.push(reward);
                }
            }
        }

        log::info!("Processed {} stake rewards", stake_rewards.len());
        Ok(stake_rewards)
    }

    async fn get_stake_accounts(&self, rpc_client: &SolanaRpcClient) -> Result<Vec<ParsedStakeAccount>> {
        log::info!("Fetching stake accounts...");

        let stake_program_id = solana_stake_program::ID;
        let rpc_client = rpc_client;

        let accounts = self
            .retry_rpc_call(|| {
                let stake_program_id = stake_program_id;
                let rpc_client = rpc_client.clone();
                async move {
                    rpc_client
                        .get_program_accounts_with_config(
                            &stake_program_id,
                            solana_client::rpc_config::RpcProgramAccountsConfig {
                                filters: Some(vec![RpcFilterType::DataSize(200)]),
                                account_config: solana_client::rpc_config::RpcAccountInfoConfig {
                                    data_slice: Some(UiDataSliceConfig { offset: 0, length: 44 }),
                                    ..Default::default()
                                },
                                with_context: None,
                                sort_results: Some(false),
                            },
                        )
                        .await
                }
                .boxed()
            })
            .await?;

        log::info!("Found {} raw stake accounts (minimal data)", accounts.len());

        // Parse accounts in smaller batches to avoid overwhelming the RPC
        let mut parsed_accounts = Vec::new();
        let batch_size = 10; // Very small batches to avoid rate limits

        for (i, (pubkey, _account)) in accounts.iter().enumerate() {
            // Fetch full account data in batches
            if i % batch_size == 0 {
                log::debug!("Fetching full data for batch starting at index {}", i);
            }

            // For now, we'll need to fetch each account individually or in small batches
            // Let's try a different approach - fetch multiple accounts at once
            if i % batch_size == 0 || i == accounts.len() - 1 {
                let start = i - (i % batch_size);
                let end = std::cmp::min(start + batch_size, accounts.len());

                if start < accounts.len() {
                    let batch_pubkeys: Vec<Pubkey> = accounts[start..end].iter().map(|(pubkey, _)| *pubkey).collect();

                    // Fetch full account data for this batch
                    match self.fetch_batch_stake_accounts(rpc_client, &batch_pubkeys).await {
                        Ok(batch_parsed) => parsed_accounts.extend(batch_parsed),
                        Err(e) => {
                            log::warn!("Failed to fetch batch {}: {}", start, e);
                        }
                    }
                }
            }
        }

        log::info!("Successfully parsed {} stake accounts", parsed_accounts.len());
        Ok(parsed_accounts)
    }

    async fn fetch_batch_stake_accounts(
        &self,
        rpc_client: &SolanaRpcClient,
        pubkeys: &[Pubkey],
    ) -> Result<Vec<ParsedStakeAccount>> {
        // Use get_multiple_accounts to fetch full data for a batch
        let accounts = rpc_client.get_multiple_accounts(pubkeys).await?;

        let mut parsed_accounts = Vec::new();

        for (pubkey, account_option) in pubkeys.iter().zip(accounts.iter()) {
            if let Some(account) = account_option {
                match Self::parse_stake_account(&pubkey.to_string(), account.data.as_slice()) {
                    Ok(parsed) => parsed_accounts.push(parsed),
                    Err(e) => {
                        log::debug!("Failed to parse stake account {}: {}", pubkey, e);
                    }
                }
            }
        }

        Ok(parsed_accounts)
    }

    fn parse_stake_account(pubkey: &str, data: &[u8]) -> Result<ParsedStakeAccount> {
        // Parse stake state using borsh
        let stake_state =
            StakeStateV2::try_from_slice(data).map_err(|e| anyhow!("Failed to deserialize stake state: {}", e))?;

        Ok(ParsedStakeAccount {
            pubkey: pubkey.to_string(),
            stake_state,
            lamports: 0, // We don't have lamports info here
        })
    }

    async fn get_inflation_rewards(
        &self,
        rpc_client: &SolanaRpcClient,
        stake_accounts: &[ParsedStakeAccount],
        epoch: u64,
    ) -> Result<Vec<(ParsedStakeAccount, Option<(u64, u64, u64)>)>> {
        log::info!("Fetching inflation rewards for epoch {}...", epoch);

        // Convert to Pubkeys
        let stake_pubkeys: Vec<Pubkey> =
            stake_accounts.iter().filter_map(|acc| Pubkey::from_str(&acc.pubkey).ok()).collect();

        if stake_pubkeys.is_empty() {
            return Ok(Vec::new());
        }

        // Get inflation rewards
        let rewards: Vec<Option<solana_client::rpc_response::RpcInflationReward>> =
            rpc_client.get_inflation_reward(&stake_pubkeys, Some(epoch)).await?;

        log::debug!("Got {} reward responses", rewards.len());

        // Map rewards back to accounts
        let mut result = Vec::new();

        for (i, stake_account) in stake_accounts.iter().enumerate() {
            if i < rewards.len() {
                if let Some(reward) = &rewards[i] {
                    // reward contains: amount, post_balance, commission
                    // We need to calculate pre_balance
                    let pre_balance = reward.post_balance.saturating_sub(reward.amount);

                    result.push((stake_account.clone(), Some((pre_balance, reward.post_balance, reward.amount))));
                } else {
                    result.push((stake_account.clone(), None));
                }
            }
        }

        Ok(result)
    }

    fn calculate_apy_estimate(&self, reward_amount: u64, stake_amount: u64) -> f64 {
        if stake_amount == 0 {
            return 0.0;
        }

        // Simple APY calculation
        // epoch_duration ~ 2 days in Solana
        let epoch_duration_days = 2.0;
        let daily_rate = reward_amount as f64 / stake_amount as f64 / epoch_duration_days;
        let annual_rate = daily_rate * 365.0;

        // Convert to percentage
        annual_rate * 100.0
    }

    async fn retry_rpc_call<F, T, E>(&self, mut f: F) -> Result<T>
    where
        F: FnMut() -> futures::future::BoxFuture<'static, Result<T, E>>,
        E: std::fmt::Debug + std::fmt::Display,
    {
        let mut last_error: Option<anyhow::Error> = None;

        for attempt in 1..=MAX_RETRIES {
            match f().await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    let error_msg = e.to_string();
                    let is_timeout = error_msg.contains("timed out") || error_msg.contains("timeout");

                    last_error = Some(anyhow!("RPC error: {}", e));

                    if attempt < MAX_RETRIES {
                        let delay = if is_timeout {
                            RETRY_DELAY_MS * (attempt as u64) * 2
                        } else {
                            RETRY_DELAY_MS * (attempt as u64)
                        };

                        log::warn!(
                            "RPC call failed (attempt {}/{}): {}. Retrying in {}ms...",
                            attempt,
                            MAX_RETRIES,
                            e,
                            delay
                        );
                        tokio::time::sleep(Duration::from_millis(delay)).await;
                    } else {
                        log::error!("RPC call failed after {} attempts: {}", MAX_RETRIES, e);
                    }
                }
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow!("Max retries exceeded")))
    }
}
