use anchor_lang::prelude::*;

// ===== External programs =====
pub const SEARCH_PID: Pubkey = pubkey!("BK63gGhwTFaDm7GUhL9cVjaXErTiMMuSJNdmVCXtm6JA");
pub const CRAFT_PID: Pubkey = pubkey!("47zgvNKykNq7B32a7bGmjCeees9EVzqLMY4swevkZQq7");

// ===== Seeds =====
pub const CONFIG_SEED: &[u8] = b"cfg";
pub const RESOURCE_AUTH_SEED: &[u8] = b"res-auth";
pub const SEARCH_AUTH_SEED: &[u8] = b"srch-auth";
pub const CRAFT_AUTH_SEED: &[u8] = b"crft-auth";