//! Event emitted when a player successfully crafts an item.

use anchor_lang::prelude::*;

/// Emitted after a successful `craft_item` call.
#[event]
pub struct ItemCrafted {
    /// The player who crafted the item.
    pub player: Pubkey,
    /// The item type that was crafted (0–3).
    pub item_type: u8,
    /// The newly minted NFT mint address.
    pub mint: Pubkey,
}
