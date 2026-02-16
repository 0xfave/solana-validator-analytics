// Re-export types for convenience
pub use solana_stake_interface::state::{Delegation, StakeStateV2};

// Custom types for our needs
#[derive(Debug, Clone)]
pub struct ParsedStakeAccount {
    pub pubkey: String,
    pub stake_state: StakeStateV2,
    pub lamports: u64,
}

impl ParsedStakeAccount {
    pub fn get_delegation(&self) -> Option<&Delegation> {
        match &self.stake_state {
            StakeStateV2::Stake(_meta, stake, _) => Some(&stake.delegation),
            _ => None,
        }
    }

    pub fn get_voter_pubkey(&self) -> Option<[u8; 32]> {
        self.get_delegation().map(|d| d.voter_pubkey.to_bytes())
    }

    pub fn is_delegated_to(&self, vote_pubkey: &[u8; 32]) -> bool {
        match self.get_voter_pubkey() {
            Some(voter) => &voter == vote_pubkey,
            None => false,
        }
    }
}
