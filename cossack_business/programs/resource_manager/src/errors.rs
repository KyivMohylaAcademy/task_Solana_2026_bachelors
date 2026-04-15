use anchor_lang::prelude::*;

#[error_code]
pub enum ResourceManagerError {
    #[msg("Resource id must be in range 0..5")]
    InvalidResourceId,
    #[msg("Amount must be greater than zero")]
    InvalidAmount,
    #[msg("Only search or crafting authorities can mint resources")]
    UnauthorizedMinter,
    #[msg("Only crafting authority can burn resources")]
    UnauthorizedBurner,
    #[msg("Invalid resource mint for selected slot")]
    InvalidResourceMint,
    #[msg("Resource mint decimals must be 0")]
    InvalidMintDecimals,
    #[msg("Invalid token account for owner/mint pair")]
    InvalidOwnerTokenAccount,
    #[msg("Item price must be positive")]
    InvalidItemPrice,
    #[msg("Expected 12 remaining accounts")]
    InvalidRemainingAccounts,
}