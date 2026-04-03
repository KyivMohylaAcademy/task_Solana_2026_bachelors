use anchor_lang::prelude::*;

/// Per-item PDA that tracks crafted NFT ownership and item classification.
#[account]
#[derive(InitSpace)]
pub struct ItemMetadata {
    /// Numeric discriminator matching [`game_common::ItemType`].
    pub item_type: u8,
    /// Current owner of the NFT according to game logic.
    pub owner: Pubkey,
    /// Mint address of the NFT represented by this metadata PDA.
    pub mint: Pubkey,
    /// Bump used for the `item-metadata` PDA derivation.
    pub bump: u8,
}
