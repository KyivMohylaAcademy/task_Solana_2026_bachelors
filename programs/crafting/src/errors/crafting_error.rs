use anchor_lang::prelude::*;

#[error_code]
pub enum CraftingError {
    #[msg("Invalid item type.")]
    InvalidItemType,

    #[msg("Not enough resources to craft this item.")]
    NotEnoughResources,
}