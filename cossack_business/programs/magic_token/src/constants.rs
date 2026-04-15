use anchor_lang::prelude::*;

/// Marketplace program allowed to trigger MagicToken minting
pub const MARKETPLACE_PROGRAM_ID: Pubkey =
    pubkey!("F6sDvWNL5wdprvhaoMwPXCYLmpTzXtRLZBkKnhymUkzy");

/// PDA seed used for marketplace CPI authorization
pub const MARKETPLACE_AUTH_SEED: &[u8] = b"marketplace-auth";

/// PDA seed controlling MagicToken mint authority
pub const MAGIC_TOKEN_AUTH_SEED: &[u8] = b"magic-token-auth";