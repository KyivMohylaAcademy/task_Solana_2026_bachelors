use anchor_lang::prelude::*;
use game_shared::{ItemType, ResourceType};

/// Central game configuration
#[account]
#[derive(InitSpace)]
pub struct GameConfig {
    pub admin: Pubkey,
    pub resource_mints: [Pubkey; ResourceType::COUNT],
    pub magic_token_mint: Pubkey,
    pub item_prices: [u64; ItemType::COUNT],
    pub search_program: Pubkey,
    pub crafting_program: Pubkey,
    pub marketplace_program: Pubkey,
    pub bump: u8,
}
