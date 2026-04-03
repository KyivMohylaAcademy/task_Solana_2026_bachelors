use anchor_lang::prelude::*;

/// Per-player on-chain state for search cooldown tracking.
#[account]
#[derive(InitSpace)]
pub struct Player {
    /// Wallet allowed to act on behalf of this player account.
    pub owner: Pubkey,
    /// Unix timestamp of the player's last successful search.
    pub last_search_timestamp: i64,
    /// Bump used for the `player` PDA derivation.
    pub bump: u8,
}
