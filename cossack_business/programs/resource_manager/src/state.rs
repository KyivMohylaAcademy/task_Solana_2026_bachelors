use anchor_lang::prelude::*;

#[account]
pub struct GameConfig {
    pub admin: Pubkey,
    pub resource_mints: [Pubkey; 6],
    pub magic_token_mint: Pubkey,
    pub item_prices: [u64; 4],
    pub bump: u8,
}

impl GameConfig {
    // 32        → admin
    // 32 * 6    → resource_mints
    // 32        → magic_token_mint
    // 8 * 4     → item_prices
    // 1         → bump
    pub const LEN: usize = 32 + 32 * 6 + 32 + 8 * 4 + 1;
}