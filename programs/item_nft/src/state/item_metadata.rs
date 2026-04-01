//! Per-item metadata PDA (program-level, separate from Metaplex metadata).

use anchor_lang::prelude::*;

/// On-chain record for each minted NFT item, storing its type, owner, and mint.
///
/// Derived with seeds `["item_metadata", mint_pubkey]`. One per minted item.
/// When the item is burned (sold on marketplace), this PDA is closed via
/// `close = owner`, returning the rent to the item's owner.
#[account]
pub struct ItemMetadata {
    /// Item type index: 0=Saber, 1=Staff, 2=Armor, 3=Bracelet.
    pub item_type: u8,
    /// Public key of the player who owns this item.
    /// Used for owner-check when selling on the marketplace.
    pub owner: Pubkey,
    /// The SPL Token mint address for this NFT.
    pub mint: Pubkey,
    /// PDA bump seed.
    pub bump: u8,
}

impl ItemMetadata {
    /// Account size: 8 (discriminator) + 1 (item_type) + 32 (owner) + 32 (mint) + 1 (bump).
    pub const SIZE: usize = 8 + 1 + 32 + 32 + 1;
}
