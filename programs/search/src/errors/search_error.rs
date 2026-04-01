//! Custom error codes for the Search program.

use anchor_lang::prelude::*;

/// Errors returned by the Search program instructions.
#[error_code]
pub enum SearchError {
    /// Returned when less than 60 seconds have passed since the player's last search.
    /// This enforces the on-chain cooldown timer.
    #[msg("Search cooldown has not expired. Wait 60 seconds between searches.")]
    CooldownNotExpired,

    /// Returned when the signer's pubkey does not match `Player.owner`.
    /// Prevents one player from searching on behalf of another.
    #[msg("Unauthorized: signer does not own this player account.")]
    Unauthorized,

    /// Returned when `remaining_accounts` does not contain exactly 6 accounts
    /// (3 pairs of [resource_mint, player_ATA]).
    #[msg("Invalid remaining accounts. Expected 6 accounts (3 pairs of mint + ATA).")]
    InvalidRemainingAccounts,
}
