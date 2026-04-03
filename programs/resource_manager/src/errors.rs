use anchor_lang::prelude::*;

#[error_code]
pub enum ResourceManagerError {
    #[msg("Invalid resource type")]
    InvalidResourceType,
    #[msg("Invalid resource mint")]
    InvalidResourceMint,
    #[msg("Invalid magic token mint")]
    InvalidMagicTokenMint,
    #[msg("Caller is not authorized")]
    UnauthorizedCaller,
    #[msg("Amount must be greater than zero")]
    InvalidAmount,
    #[msg("Item price must be greater than zero")]
    InvalidItemPrice,
    #[msg("Invalid token account owner")]
    InvalidTokenOwner,
}

