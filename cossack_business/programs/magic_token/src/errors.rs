use anchor_lang::prelude::*;

#[error_code]
pub enum MagicTokenError {
    #[msg("Amount must be greater than zero")]
    InvalidAmount,

    #[msg("Unauthorized marketplace mint attempt")]
    UnauthorizedMint,

    #[msg("Invalid MagicToken mint")]
    InvalidMagicMint,

    #[msg("Token account does not match expected owner or mint")]
    InvalidOwnerTokenAccount,
}