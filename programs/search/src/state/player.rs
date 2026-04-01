use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Player {
    pub owner: Pubkey,
    pub last_search_timestamp: i64,
    pub last_rolls: [u8; 3],
    pub pending_rewards: bool,
    pub claim_mask: u8,
    pub bump: u8,
}