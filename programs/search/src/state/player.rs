//! Player account PDA — stores per-player state for the search mechanic.

use anchor_lang::prelude::*;

/// Per-player PDA that tracks the player's identity and search cooldown state.
///
/// Derived with seeds `["player", owner_pubkey]`. One per registered player.
/// The `last_search_timestamp` field is the core of the 60-second on-chain timer:
/// each `search_resources` call checks `Clock::unix_timestamp - last_search_timestamp >= 60`.
#[account]
pub struct Player {
    /// The player's wallet public key. Used for owner-check constraints.
    pub owner: Pubkey,
    /// Unix timestamp of the player's most recent search. Starts at 0 (no cooldown
    /// on first search). Updated to `Clock::unix_timestamp` after each successful search.
    pub last_search_timestamp: i64,
    /// PDA bump seed.
    pub bump: u8,
}

impl Player {
    /// Account size: 8 (discriminator) + 32 (owner) + 8 (timestamp) + 1 (bump).
    pub const SIZE: usize = 8 + 32 + 8 + 1;
}
