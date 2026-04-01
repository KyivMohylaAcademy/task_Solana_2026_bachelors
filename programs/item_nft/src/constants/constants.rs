//! Constants for the Item NFT program.

/// PDA seed for the singleton `ItemNftAuthority` account.
/// Derivation: `PDA(program_id, ["item_nft_authority"])`.
pub const ITEM_NFT_AUTHORITY_SEED: &[u8] = b"item_nft_authority";

/// PDA seed prefix for per-item `ItemMetadata` accounts.
/// Derivation: `PDA(program_id, ["item_metadata", mint_pubkey])`.
pub const ITEM_METADATA_SEED: &[u8] = b"item_metadata";

/// Total number of craftable item types (Saber, Staff, Armor, Bracelet).
pub const ITEM_TYPE_COUNT: u8 = 4;

/// Names for the 4 craftable items, indexed 0–3.
pub const ITEM_NAMES: [&str; 4] = [
    "Cossack Saber",
    "Elder's Staff",
    "Charakternyk Armor",
    "Battle Bracelet",
];

/// Ticker symbols for the 4 item NFTs, indexed 0–3.
pub const ITEM_SYMBOLS: [&str; 4] = ["SABER", "STAFF", "ARMOR", "BRACELET"];
