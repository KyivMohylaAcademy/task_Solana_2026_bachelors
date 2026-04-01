//! Constants for the MagicToken program.

/// PDA seed for the singleton `MagicTokenAuthority` account.
/// Derivation: `PDA(program_id, ["magic_token_authority"])`.
pub const MAGIC_TOKEN_AUTHORITY_SEED: &[u8] = b"magic_token_authority";
