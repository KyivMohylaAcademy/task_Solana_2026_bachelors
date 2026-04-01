//! Custom error codes for the Marketplace program.

use anchor_lang::prelude::*;

/// Errors returned by the Marketplace program instructions.
#[error_code]
pub enum MarketplaceError {
    /// Returned when the item's `item_type` exceeds the `item_prices` array bounds.
    #[msg("Invalid item type.")]
    InvalidItemType,

    /// Returned when `item_metadata.owner != seller` — prevents selling items
    /// that belong to another player.
    #[msg("Seller does not own this item.")]
    NotItemOwner,

    /// Returned when the provided MagicToken mint does not match `GameConfig.magic_token_mint`.
    #[msg("Invalid MagicToken mint address.")]
    InvalidMagicTokenMint,
}
