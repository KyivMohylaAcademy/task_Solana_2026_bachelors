use anchor_lang::prelude::*;

#[error_code]
pub enum SearchError {
    #[msg("Search cooldown has not elapsed")]
    CooldownActive,
    #[msg("Player ownership mismatch")]
    InvalidPlayerOwner,
    #[msg("Invalid remaining accounts layout")]
    InvalidRemainingAccounts,
    #[msg("Invalid resource mint")]
    InvalidResourceMint,
    #[msg("Invalid resource token account")]
    InvalidResourceTokenAccount,
}

