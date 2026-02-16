use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use solana_client::{
    nonblocking::rpc_client::RpcClient,
    rpc_config::{
        CommitmentConfig, RpcBlockConfig, RpcLeaderScheduleConfig, RpcProgramAccountsConfig, TransactionDetails,
    },
    rpc_response::{RpcLeaderSchedule, RpcVoteAccountInfo, UiConfirmedBlock},
};
use solana_sdk::{account::Account, epoch_info::EpochInfo, epoch_schedule::EpochSchedule, pubkey::Pubkey};

const DEFAULT_TIMEOUT_SECS: u64 = 120;

#[derive(Clone)]
pub struct SolanaRpcClient {
    client: Arc<RpcClient>,
}

impl SolanaRpcClient {
    pub fn new(rpc_url: &str) -> Self {
        let client = RpcClient::new_with_commitment(rpc_url.to_string(), CommitmentConfig::confirmed());

        Self { client: Arc::new(client) }
    }

    pub fn new_with_timeout(rpc_url: &str, timeout_secs: u64) -> Self {
        let client = RpcClient::new_with_timeout_and_commitment(
            rpc_url.to_string(),
            Duration::from_secs(timeout_secs),
            CommitmentConfig::confirmed(),
        );

        Self { client: Arc::new(client) }
    }

    pub fn new_with_defaults(rpc_url: &str) -> Self {
        Self::new_with_timeout(rpc_url, DEFAULT_TIMEOUT_SECS)
    }

    pub async fn get_current_epoch(&self) -> Result<u64> {
        let epoch_info = self.client.get_epoch_info().await?;
        Ok(epoch_info.epoch)
    }

    pub async fn get_vote_accounts(&self) -> Result<Vec<RpcVoteAccountInfo>> {
        let vote_accounts = self.client.get_vote_accounts().await?;
        Ok(vote_accounts.current)
    }

    pub async fn get_block(&self, slot: u64) -> Result<Option<UiConfirmedBlock>> {
        let config = RpcBlockConfig {
            // Use the new enum type
            transaction_details: Some(TransactionDetails::Full),
            rewards: Some(true),
            commitment: Some(CommitmentConfig::confirmed()),
            max_supported_transaction_version: Some(0),
            ..RpcBlockConfig::default()
        };

        let block = self.client.get_block_with_config(slot, config).await?;
        Ok(Some(block))
    }

    pub async fn get_slot(&self) -> Result<u64> {
        let slot = self.client.get_slot().await?;
        Ok(slot)
    }

    pub async fn get_leader_schedule_for_epoch(&self, epoch: u64) -> Result<Option<RpcLeaderSchedule>> {
        let schedule = self
            .client
            .get_leader_schedule_with_config(
                Some(epoch),
                RpcLeaderScheduleConfig { commitment: Some(CommitmentConfig::confirmed()), identity: None },
            )
            .await?;
        Ok(schedule)
    }

    pub async fn get_epoch_schedule(&self) -> Result<EpochSchedule> {
        let schedule = self.client.get_epoch_schedule().await?;
        Ok(schedule)
    }

    pub async fn get_epoch_info(&self) -> Result<EpochInfo> {
        let info = self.client.get_epoch_info().await?;
        Ok(info)
    }

    pub async fn get_program_accounts_with_config(
        &self,
        pubkey: &Pubkey,
        config: RpcProgramAccountsConfig,
    ) -> Result<Vec<(Pubkey, Account)>> {
        let accounts = self.client.get_program_ui_accounts_with_config(pubkey, config).await?;
        let mut result = Vec::new();

        for (pubkey, ui_account) in accounts {
            let data_str = match ui_account.data {
                solana_account_decoder::UiAccountData::Binary(binary_data, _) => binary_data,
                solana_account_decoder::UiAccountData::Json(_) => continue,
                solana_account_decoder::UiAccountData::LegacyBinary(binary_data) => binary_data,
            };
            let data = bs58::decode(data_str).into_vec().unwrap_or_default();

            let account = Account {
                lamports: ui_account.lamports,
                data,
                owner: ui_account.owner.parse().unwrap_or_default(),
                executable: ui_account.executable,
                rent_epoch: ui_account.rent_epoch,
            };
            result.push((pubkey, account));
        }

        Ok(result)
    }

    pub async fn get_inflation_reward(
        &self,
        addresses: &[Pubkey],
        epoch: Option<u64>,
    ) -> Result<Vec<Option<solana_client::rpc_response::RpcInflationReward>>> {
        let rewards = self.client.get_inflation_reward(addresses, epoch).await?;
        Ok(rewards)
    }

    pub async fn get_multiple_accounts(&self, pubkeys: &[Pubkey]) -> Result<Vec<Option<solana_sdk::account::Account>>> {
        let accounts = self.client.get_multiple_accounts(pubkeys).await?;
        Ok(accounts)
    }
}
