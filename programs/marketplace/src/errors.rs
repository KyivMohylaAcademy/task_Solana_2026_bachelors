use anchor_lang::prelude::*;

#[error_code]
pub enum MarketplaceError {
    #[msg("Invalid item type")]
    InvalidItemType,
    #[msg("Invalid item mint")]
    InvalidItemMint,
    #[msg("Invalid magic token mint")]
    InvalidMagicTokenMint,
    #[msg("Invalid item owner")]
    InvalidItemOwner,
    #[msg("Invalid listing seller")]
    InvalidListingSeller,
    #[msg("Invalid marketplace vault account")]
    InvalidVaultAccount,
    #[msg("Invalid buyer item token account")]
    InvalidBuyerItemAccount,
    #[msg("Invalid buyer reward token account")]
    InvalidBuyerRewardAccount,
    #[msg("Invalid seller reward token account")]
    InvalidSellerRewardAccount,
    #[msg("Insufficient MagicToken balance")]
    InsufficientMagicTokenBalance,
    #[msg("NFT amount must be exactly one")]
    InvalidNftAmount,
}
