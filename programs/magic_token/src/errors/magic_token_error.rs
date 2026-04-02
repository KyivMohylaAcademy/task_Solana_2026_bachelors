use anchor_lang::prelude::*;

#[error_code]
pub enum MagicTokenError {
    #[msg("MagicToken mint does not match config.")]
    InvalidMagicTokenMint,

    #[msg("Reward amount must be greater than zero.")]
    InvalidRewardAmount,

    #[msg("Invalid marketplace program.")]
    InvalidMarketplaceProgram,
}