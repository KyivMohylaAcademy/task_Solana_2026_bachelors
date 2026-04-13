use anchor_lang::prelude::*;

/// Per-player PDA tracking the search cooldown
#[account]
#[derive(InitSpace)]
pub struct Player {
    pub owner: Pubkey,
    pub last_search_timestamp: i64,
    pub bump: u8,
}
