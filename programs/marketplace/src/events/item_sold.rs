//! Event emitted when a player sells an item on the marketplace.

use anchor_lang::prelude::*;

/// Emitted after a successful `sell_item` call.
#[event]
pub struct ItemSold {
    /// The player who sold the item.
    pub seller: Pubkey,
    /// The type of item sold (0–3).
    pub item_type: u8,
    /// The MagicToken price paid for the item.
    pub price: u64,
    /// The NFT mint address of the sold item.
    pub item_mint: Pubkey,
}
