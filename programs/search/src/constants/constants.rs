//! Constants for the Search program.

/// PDA seed prefix for per-player `Player` accounts.
/// Derivation: `PDA(program_id, ["player", owner_pubkey])`.
pub const PLAYER_SEED: &[u8] = b"player";

/// Cooldown period in seconds between consecutive searches.
/// Enforced on-chain by comparing `Clock::unix_timestamp` with
/// `Player.last_search_timestamp`. A player must wait at least
/// 60 seconds between searches (unless it's their first search).
pub const SEARCH_COOLDOWN: i64 = 60;

/// Number of resource tokens awarded per successful search.
/// Each search yields exactly 3 resource tokens (one per remaining_accounts pair).
pub const RESOURCES_PER_SEARCH: u8 = 3;

/// Total number of distinct resource types in the game (0–5).
/// Used for modular arithmetic when generating pseudo-random resource indices.
pub const RESOURCE_TYPE_COUNT: u8 = 6;
