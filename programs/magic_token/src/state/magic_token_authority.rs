//! Global authority PDA for the MagicToken program.

use anchor_lang::prelude::*;

/// Singleton PDA that acts as the mint authority for the MagicToken Token-2022 mint.
///
/// Derived with seed `"magic_token_authority"`. Stores the admin who set it up,
/// the specific mint address it controls, the program authorized to mint via CPI,
/// and the PDA bump for signing.
#[account]
pub struct MagicTokenAuthority {
    /// Admin who initialized this authority (used for access control on metadata init).
    pub admin: Pubkey,
    /// The Token-2022 mint address this authority controls.
    /// Validated via `has_one` constraint to prevent mint spoofing.
    pub mint: Pubkey,
    /// The only program allowed to invoke `mint_magic_token` via CPI (marketplace).
    /// Verified at mint-time using the Instructions sysvar.
    pub authorized_minter: Pubkey,
    /// PDA bump seed for deterministic signing in CPI calls.
    pub bump: u8,
}

impl MagicTokenAuthority {
    /// Account size: 8 (discriminator) + 32 (admin) + 32 (mint) + 32 (authorized_minter) + 1 (bump).
    pub const SIZE: usize = 8 + 32 + 32 + 32 + 1;
}
