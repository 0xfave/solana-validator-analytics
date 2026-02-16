use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorPerformance {
    pub epoch: u64,
    pub validator_pubkey: String,
    pub vote_pubkey: String,
    pub identity_pubkey: String,
    pub slots_assigned: u64,
    pub slots_skipped: u64,
    pub slots_voted: u64,
    pub skip_rate: f64,
    pub credits_earned: u64,
    pub credits_previous_epoch: u64,
    pub credits_total: u64,
    pub avg_vote_latency_ms: f64,
    pub activated_stake: u64,
    pub commission: u8,
    pub epoch_start_time: DateTime<Utc>,
    pub epoch_end_time: DateTime<Utc>,
    pub inserted_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StakeReward {
    pub epoch: u64,
    pub stake_account: String,
    pub validator_pubkey: String,
    pub pre_balance: u64,
    pub post_balance: u64,
    pub reward_amount: i64,
    pub apy_estimate: f64,
    pub withdrawer: String,
    pub stake_authority: String,
    pub activation_epoch: u64,
    pub deactivation_epoch: u64,
    pub calculated_at: DateTime<Utc>,
    pub epoch_end_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpochSummary {
    pub epoch: u64,
    pub total_active_stake: u64,
    pub total_rewards: u64,
    pub average_apy: f64,
    pub participation_rate: f64,
    pub total_validators: u32,
    pub active_validators: u32,
    pub delinquent_validators: u32,
    pub avg_skip_rate: f64,
    pub epoch_start_slot: u64,
    pub epoch_end_slot: u64,
    pub epoch_start_time: DateTime<Utc>,
    pub epoch_end_time: DateTime<Utc>,
    pub epoch_duration_seconds: f64,
    pub inserted_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoteTransaction {
    pub slot: u64,
    pub validator_vote_pubkey: String,
    pub timestamp: DateTime<Utc>,
    pub vote_hash: String,
    pub slots: Vec<u64>,
    pub vote_latency_ms: Option<f64>,
}
