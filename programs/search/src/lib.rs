//! # Search Program
//!
//! Handles player registration and resource discovery in the "Cossack Business" game.
//! This is the primary entry point for new players and the main resource acquisition
//! mechanism (players "search" the world to find random resources).
//!
//! ## 60-Second On-Chain Cooldown Timer
//! The core game mechanic: each player can search for resources at most once every
//! 60 seconds. This is enforced entirely on-chain using:
//! - `Player` PDA with `last_search_timestamp: i64` — stores the Unix timestamp
//!   of the player's last search.
//! - `Clock::get()?.unix_timestamp` — reads the current on-chain time.
//! - Validation: `elapsed >= SEARCH_COOLDOWN (60s) || last_search_timestamp == 0`.
//!
//! ## PDA Architecture
//! - `Player` PDA (seed: `"player" + owner_pubkey`) — per-player account storing
//!   the owner's pubkey, the last search timestamp, and the PDA bump.
//!
//! ## CPI Flow
//! - `search_resources` calls `resource_manager::mint_resource` via CPI for each
//!   discovered resource, passing the resource mint and player's ATA as remaining accounts.
//!
//! ## Pseudo-Random Resource Selection
//! Uses SHA-256 hash of `(timestamp, slot, player_pubkey)` to generate pseudo-random
//! indices determining which 3 resource types the player discovers.

use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("AFWFKALMppdWQT3wy7j8fFvjMESsxGkk8BKpoEztoBoT");

#[program]
pub mod search {
    use super::*;

    /// Registers a new player by creating their `Player` PDA.
    /// Sets `last_search_timestamp = 0` so the first search has no cooldown.
    /// The player must sign the transaction (owner check).
    pub fn initialize_player(ctx: Context<InitializePlayer>) -> Result<()> {
        instructions::initialize_player::initialize_player_handler(ctx)
    }

    /// Searches for resources: checks the 60-second cooldown, generates pseudo-random
    /// resource indices, mints 1 token of each via CPI to `resource_manager`, and
    /// updates the player's `last_search_timestamp`.
    /// Uses `remaining_accounts` to pass 3 pairs of (mint, ATA).
    pub fn search_resources<'info>(
        ctx: Context<'_, '_, 'info, 'info, SearchResources<'info>>,
    ) -> Result<()> {
        instructions::search_resources::search_resources_handler(ctx)
    }
}
