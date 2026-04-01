//! Custom error codes for the MagicToken program.

use anchor_lang::prelude::*;

/// Errors returned by the MagicToken program instructions.
#[error_code]
pub enum MagicTokenError {
    /// Returned when the mint amount is zero.
    #[msg("Amount must be greater than 0.")]
    InvalidAmount,

    /// Returned when the provided mint does not match the one stored in `MagicTokenAuthority`.
    #[msg("Invalid mint address.")]
    InvalidMint,

    /// Returned when the signer is not the admin recorded in `MagicTokenAuthority`.
    #[msg("Unauthorized access.")]
    Unauthorized,
}
