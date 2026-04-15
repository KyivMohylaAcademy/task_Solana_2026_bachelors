use anchor_lang::prelude::*;

// --- Program-specific constants ---
pub const CRAFTING_PROGRAM: Pubkey = pubkey!("47zgvNKykNq7B32a7bGmjCeees9EVzqLMY4swevkZQq7");
pub const MARKETPLACE_PROGRAM: Pubkey = pubkey!("F6sDvWNL5wdprvhaoMwPXCYLmpTzXtRLZBkKnhymUkzy");

// --- Seed constants ---
pub const ITEM_METADATA_SEED: &[u8] = b"item_metadata";
pub const CRAFTING_SEED: &[u8] = b"crafting-authority";
pub const MARKETPLACE_SEED: &[u8] = b"marketplace-authority";
pub const AUTHORITY_SEED: &[u8] = b"item_authority";