use anchor_lang::prelude::*;

#[error_code]
pub enum MagicTokenError {
    #[msg("Caller is not authorized")]
    UnauthorizedCaller,
    #[msg("Amount must be greater than zero")]
    InvalidAmount,
    #[msg("Invalid MagicToken mint")]
    InvalidMagicTokenMint,
}
