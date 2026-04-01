//! Custom error codes for the Resource Manager program.

use anchor_lang::prelude::*;

/// Errors returned by the Resource Manager program instructions.
#[error_code]
pub enum ResourceManagerError {
    /// Returned when `resource_id` >= RESOURCE_COUNT (6).
    #[msg("Invalid resource ID. Must be 0-5.")]
    InvalidResourceId,

    /// Returned when a mint or burn amount is zero.
    #[msg("Amount must be greater than 0.")]
    InvalidAmount,

    /// Returned when the caller is not the admin recorded in `ResourceAuthority`.
    #[msg("Unauthorized access.")]
    Unauthorized,
}
