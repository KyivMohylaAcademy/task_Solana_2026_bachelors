use anchor_lang::prelude::*;

#[account]
pub struct PlayerState {
    /// The wallet that owns this player account.
    pub owner: Pubkey,
    /// Unix timestamp of the last successful search.
    pub last_search_timestamp: i64,
    /// Bump seed for the PDA.
    pub bump: u8,
}

impl PlayerState {
    /// Total byte length of the account data (excluding discriminator).
    pub const LEN: usize = 32 + 8 + 1;
}