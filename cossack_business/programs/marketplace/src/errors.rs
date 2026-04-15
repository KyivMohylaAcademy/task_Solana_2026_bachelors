use anchor_lang::prelude::*;

#[error_code]
pub enum MarketplaceError {
    #[msg("Same user")]
    SameUser,
    #[msg("Invalid seller")]
    InvalidSeller,
    #[msg("Invalid item type")]
    InvalidItemType,
    #[msg("Invalid price")]
    InvalidPrice,
}