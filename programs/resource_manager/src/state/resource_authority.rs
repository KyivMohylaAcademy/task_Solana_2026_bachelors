//! Global authority PDA for the Resource Manager program.

use anchor_lang::prelude::*;

/// Singleton PDA that acts as the mint authority for all 6 resource Token-2022 mints.
///
/// Derived with seed `"resource_authority"`. Only one instance exists per program deployment.
/// The `admin` field records who initialized the authority (used for access control on
/// `create_resource_mint`). The `bump` is stored for deterministic PDA signing in CPIs.
#[account]
pub struct ResourceAuthority {
    /// The admin who initialized this authority and can register new resource mints.
    pub admin: Pubkey,
    /// PDA bump seed, stored to avoid recomputation during CPI signing.
    pub bump: u8,
}

impl ResourceAuthority {
    /// Account size: 8 (discriminator) + 32 (admin Pubkey) + 1 (bump).
    pub const SIZE: usize = 8 + 32 + 1;
}
