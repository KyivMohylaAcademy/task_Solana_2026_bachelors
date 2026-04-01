use anchor_lang::prelude::*;

#[error_code]
pub enum ItemNftError {
    #[msg("Invalid item type.")]
    InvalidItemType,
}