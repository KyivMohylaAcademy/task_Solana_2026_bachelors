use anchor_lang::prelude::*;
use game_common::{ITEM_COUNT, RESOURCE_COUNT};

/// Global configuration shared by all game programs.
#[account]
#[derive(InitSpace)]
pub struct GameConfig {
    /// Admin that initialized the game configuration.
    pub admin: Pubkey,
    /// Canonical Token-2022 mint addresses for the six base resources.
    pub resource_mints: [Pubkey; RESOURCE_COUNT],
    /// Canonical Token-2022 mint address for MagicToken rewards.
    pub magic_token_mint: Pubkey,
    /// Marketplace prices indexed by [`game_common::ItemType`].
    pub item_prices: [u64; ITEM_COUNT],
    /// Bump used for the `game-config` PDA derivation.
    pub bump: u8,
}
