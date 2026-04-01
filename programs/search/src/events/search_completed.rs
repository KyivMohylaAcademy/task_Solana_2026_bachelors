//! Event emitted when a player successfully completes a resource search.

use anchor_lang::prelude::*;

/// Emitted after a successful `search_resources` call.
/// Can be consumed by off-chain indexers or front-end listeners.
#[event]
pub struct SearchCompleted {
    /// The player's owner public key.
    pub player: Pubkey,
    /// The 3 pseudo-random resource type indices that were discovered (0–5 each).
    pub resources: [u8; 3],
    /// The on-chain Unix timestamp when the search was performed.
    pub timestamp: i64,
}
