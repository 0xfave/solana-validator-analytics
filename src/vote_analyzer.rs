use std::collections::HashMap;

use anyhow::Result;
use chrono::{DateTime, Utc};
use solana_client::rpc_response::{RpcLeaderSchedule, RpcVoteAccountInfo};

use crate::{
    models::{ValidatorPerformance, VoteTransaction},
    rpc_client::SolanaRpcClient,
};

pub struct VoteAnalyzer;

impl VoteAnalyzer {
    pub async fn fetch_vote_transactions(
        &self,
        rpc_client: &SolanaRpcClient,
        epoch: u64,
    ) -> Result<HashMap<String, Vec<VoteTransaction>>> {
        // This is simplified - in production you'd fetch blocks and parse vote transactions
        // For now, we'll get vote accounts and use their credits as a proxy
        log::warn!("Using simplified vote transaction fetching - will implement full parsing");
        Ok(HashMap::new())
    }

    fn get_slots_assigned(&self, validator_pubkey: &str, leader_schedule: &Option<RpcLeaderSchedule>) -> u64 {
        match leader_schedule {
            Some(schedule) => {
                // Directly access the HashMap
                if let Some(slots) = schedule.get(validator_pubkey) {
                    slots.len() as u64
                } else {
                    0
                }
            }
            None => 0,
        }
    }

    fn get_epoch_credits_tuple(&self, vote_account: &RpcVoteAccountInfo, target_epoch: u64) -> Option<(u64, u64, u64)> {
        // Find the epoch in epoch_credits vector
        for (epoch, credits, previous_credits) in &vote_account.epoch_credits {
            if *epoch == target_epoch {
                return Some((*epoch, *credits, *previous_credits));
            }
        }
        None
    }

    fn calculate_skip_rate(&self, credits_earned: u64, slots_assigned: u64) -> Result<f64> {
        if slots_assigned == 0 {
            return Ok(0.0);
        }

        const CREDITS_PER_VOTE: u64 = 32;
        let slots_voted = credits_earned / CREDITS_PER_VOTE;

        if slots_voted > slots_assigned {
            // This can happen if validator voted in more slots than assigned (edge case)
            log::warn!("Validator has more votes ({}) than assignments ({})", slots_voted, slots_assigned);
            return Ok(0.0);
        }

        let skipped = slots_assigned - slots_voted;
        let skip_rate = (skipped as f64 / slots_assigned as f64) * 100.0;

        Ok(skip_rate)
    }

    // Helper function to extract credits for a specific epoch
    fn get_epoch_credits(&self, vote_account: &RpcVoteAccountInfo, target_epoch: u64) -> u64 {
        for (epoch, credits, _previous_credits) in &vote_account.epoch_credits {
            if *epoch == target_epoch {
                return *credits;
            }
        }

        // If we don't find the epoch, the vote account might be new or inactive
        // Return 0 - this will result in 100% skip rate for that epoch
        0
    }

    fn get_average_vote_latency(&self, vote_pubkey: &str, vote_txns: &HashMap<String, Vec<VoteTransaction>>) -> f64 {
        if let Some(txns) = vote_txns.get(vote_pubkey) {
            let total_latency: f64 = txns.iter().filter_map(|txn| txn.vote_latency_ms).sum();

            if !txns.is_empty() {
                return total_latency / txns.len() as f64;
            }
        }
        0.0
    }

    fn calculate_validator_performance(
        &self,
        vote_account: &RpcVoteAccountInfo,
        leader_schedule: &Option<RpcLeaderSchedule>,
        vote_txns: &HashMap<String, Vec<VoteTransaction>>,
        epoch: u64,
        epoch_start_time: DateTime<Utc>,
        epoch_end_time: DateTime<Utc>,
    ) -> Result<ValidatorPerformance> {
        // Get validator pubkey
        let validator_pubkey = &vote_account.node_pubkey;

        // calculate slots assigned from leader schedule
        let slots_assigned = self.get_slots_assigned(validator_pubkey, leader_schedule);

        // Get epoch credits tuple (epoch, current_credits, previous_credits)
        let credits_tuple = self.get_epoch_credits_tuple(vote_account, epoch);

        let (credits_earned, credits_total, credits_previous_epoch) = match credits_tuple {
            Some((_, current_credits, previous_credits)) => {
                // credits_earned = current_credits - previous_credits
                let earned = current_credits.saturating_sub(previous_credits);
                (earned, current_credits, previous_credits)
            }
            None => {
                // If we don't find the epoch, the vote account might be new or inactive
                // For new validators in their first epoch, previous_credits = 0
                (0, 0, 0)
            }
        };

        // Calculate skip rate
        let skip_rate = self.calculate_skip_rate(credits_earned, slots_assigned)?;

        // Calculate slots voted and skipped
        const CREDITS_PER_VOTE: u64 = 32;
        let slots_voted = credits_earned / CREDITS_PER_VOTE;
        let slots_skipped = if slots_voted <= slots_assigned { slots_assigned - slots_voted } else { 0 };

        // Get vote latency from transaction data
        let avg_vote_latency_ms = self.get_average_vote_latency(&vote_account.vote_pubkey, vote_txns);

        Ok(ValidatorPerformance {
            epoch,
            validator_pubkey: vote_account.node_pubkey.clone(),
            vote_pubkey: vote_account.vote_pubkey.clone(),
            identity_pubkey: vote_account.node_pubkey.clone(),
            slots_assigned,
            slots_skipped,
            slots_voted,
            skip_rate,
            credits_earned,
            credits_previous_epoch,
            credits_total,
            avg_vote_latency_ms,
            activated_stake: vote_account.activated_stake,
            commission: vote_account.commission,
            epoch_start_time,
            epoch_end_time,
            inserted_at: Utc::now(),
        })
    }

    pub async fn analyze_epoch(
        &self,
        rpc_client: &SolanaRpcClient,
        epoch: u64,
        epoch_start_time: DateTime<Utc>,
        epoch_end_time: DateTime<Utc>,
    ) -> Result<Vec<ValidatorPerformance>> {
        log::info!("Analyzing epoch {}...", epoch);

        // Get vote accounts for this epoch
        let vote_accounts = rpc_client.get_vote_accounts().await?;

        // Get leader schedule for this epoch
        let leader_schedule = rpc_client.get_leader_schedule_for_epoch(epoch).await?;

        // get vote txns for this epoch
        let vote_txns = self.fetch_vote_transactions(rpc_client, epoch).await?;

        // calculate performance
        let mut performances = Vec::new();

        for vote_account in vote_accounts {
            match self.calculate_validator_performance(
                &vote_account,
                &leader_schedule,
                &vote_txns,
                epoch,
                epoch_start_time,
                epoch_end_time,
            ) {
                Ok(performance) => performances.push(performance),
                Err(e) => {
                    log::warn!("Failed to calculate performance for {}: {}", vote_account.node_pubkey, e);
                }
            }
        }

        log::info!("Analyzed {} validators for epoch {}", performances.len(), epoch);
        Ok(performances)
    }
}
