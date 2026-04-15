use anchor_lang::prelude::*;

#[error_code]
pub enum SearchError {
    #[msg("Player owner mismatch")]
    InvalidOwner,
    #[msg("Search cooldown is still active")]
    SearchCooldownActive,
}