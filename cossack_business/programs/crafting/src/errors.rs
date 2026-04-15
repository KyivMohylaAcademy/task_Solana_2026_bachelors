use anchor_lang::prelude::*;

#[error_code]
pub enum CraftingError {
    #[msg("Item type must be in range 0..3")]
    InvalidItemType,
    #[msg("Item URI cannot be empty")]
    InvalidUri,
}