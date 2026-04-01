//! Constants for the Marketplace program.

/// PDA seed for the singleton `GameConfig` account.
/// Derivation: `PDA(program_id, ["game_config"])`.
pub const GAME_CONFIG_SEED: &[u8] = b"game_config";
