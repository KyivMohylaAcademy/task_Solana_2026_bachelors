use anchor_lang::prelude::*;

#[account]
pub struct ItemMetadata {
    /// Category index of the item (0-3)
    pub item_type: u8,
    /// Current owner of the NFT
    pub owner: Pubkey,
    /// Mint address of the NFT
    pub mint: Pubkey,
    /// Associated token account holding the NFT
    pub ata: Pubkey,
    /// Bump seed for the ItemMetadata PDA
    pub bump: u8,
}

impl ItemMetadata {
    /// Total byte size of the account data
    pub const LEN: usize = 1   // item_type
        + 32                   // owner
        + 32                   // mint
        + 32                   // ata
        + 1;                   // bump
}