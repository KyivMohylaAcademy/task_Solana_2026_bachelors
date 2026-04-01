//! Game configuration PDA — stores economic parameters for the marketplace.

use anchor_lang::prelude::*;

/// Singleton PDA holding the game's economic configuration.
///
/// Derived with seed `"game_config"`. Created once during setup.
/// Stores all mint addresses and item prices needed by the marketplace.
#[account]
pub struct GameConfig {
    /// Admin who initialized the config.
    pub admin: Pubkey,
    /// The 6 resource Token-2022 mint addresses (indexed 0–5: Wood through Diamond).
    pub resource_mints: [Pubkey; 6],
    /// The MagicToken Token-2022 mint address. This can be any SPL Token —
    /// the game is not hardcoded to a specific MagicToken mint.
    pub magic_token_mint: Pubkey,
    /// Prices in MagicToken units for each item type (0–3):
    /// [Saber=10, Staff=15, Armor=20, Bracelet=25].
    pub item_prices: [u64; 4],
    /// PDA bump seed.
    pub bump: u8,
}

impl GameConfig {
    /// Account size: 8 (discriminator) + 32 (admin) + 32*6 (resource_mints)
    /// + 32 (magic_token_mint) + 8*4 (item_prices) + 1 (bump).
    pub const SIZE: usize = 8 + 32 + (32 * 6) + 32 + (8 * 4) + 1;
}
