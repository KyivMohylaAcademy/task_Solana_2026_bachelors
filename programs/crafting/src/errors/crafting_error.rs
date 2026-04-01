//! Custom error codes for the Crafting program.

use anchor_lang::prelude::*;

/// Errors returned by the Crafting program instructions.
#[error_code]
pub enum CraftingError {
    /// Returned when `item_type` is not 0, 1, 2, or 3.
    #[msg("Invalid item type. Must be 0-3.")]
    InvalidItemType,

    /// Returned when `remaining_accounts` does not contain enough pairs
    /// of `[mint, ATA]` for all non-zero recipe ingredients.
    #[msg("Insufficient accounts provided for the recipe.")]
    InsufficientAccounts,
}
