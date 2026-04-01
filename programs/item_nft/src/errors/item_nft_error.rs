//! Custom error codes for the Item NFT program.

use anchor_lang::prelude::*;

/// Errors returned by the Item NFT program instructions.
#[error_code]
pub enum ItemNftError {
    /// Returned when `item_type` >= ITEM_TYPE_COUNT (4).
    #[msg("Invalid item type. Must be 0-3.")]
    InvalidItemType,

    /// Returned when the caller lacks permission for the requested operation.
    #[msg("Unauthorized access.")]
    Unauthorized,
}
