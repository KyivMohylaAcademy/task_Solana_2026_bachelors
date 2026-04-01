//! Constants for the Resource Manager program.

/// PDA seed for the global `ResourceAuthority` account.
/// Derivation: `PDA(program_id, ["resource_authority"])`.
pub const RESOURCE_AUTHORITY_SEED: &[u8] = b"resource_authority";

/// PDA seed prefix for per-resource `ResourceMintInfo` accounts.
/// Derivation: `PDA(program_id, ["resource_mint", resource_id])`.
pub const RESOURCE_MINT_SEED: &[u8] = b"resource_mint";

/// Total number of distinct resource types in the game (Wood through Diamond).
pub const RESOURCE_COUNT: u8 = 6;

/// Names for the 6 resource types, indexed 0–5.
pub const RESOURCE_NAMES: [&str; 6] = ["Wood", "Iron", "Gold", "Leather", "Stone", "Diamond"];

/// Ticker symbols for the 6 resource Token-2022 mints, indexed 0–5.
pub const RESOURCE_SYMBOLS: [&str; 6] = ["WOOD", "IRON", "GOLD", "LEATHER", "STONE", "DIAMOND"];
