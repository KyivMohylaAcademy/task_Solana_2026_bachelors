use anchor_lang::prelude::*;

#[error_code]
pub enum CraftingError {
    #[msg("Invalid item type")]
    InvalidItemType,
    #[msg("Invalid resource account layout")]
    InvalidRemainingAccounts,
    #[msg("Invalid resource mint")]
    InvalidResourceMint,
    #[msg("Invalid resource token account")]
    InvalidResourceTokenAccount,
    #[msg("Insufficient resources for recipe")]
    InsufficientResources,
}

