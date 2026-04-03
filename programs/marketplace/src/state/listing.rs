use anchor_lang::prelude::*;

/// Marketplace listing state for one NFT held in escrow.
#[account]
#[derive(InitSpace)]
pub struct Listing {
    /// Wallet that listed the NFT for sale.
    pub seller: Pubkey,
    /// Mint address of the listed NFT.
    pub item_mint: Pubkey,
    /// Numeric discriminator matching [`game_common::ItemType`].
    pub item_type: u8,
    /// Fixed MagicToken price used for purchase.
    pub price: u64,
    /// Bump used for the `listing` PDA derivation.
    pub bump: u8,
}
