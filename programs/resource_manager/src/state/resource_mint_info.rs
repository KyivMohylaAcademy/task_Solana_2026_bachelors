//! Per-resource mint registry PDA.

use anchor_lang::prelude::*;

/// On-chain registry that maps a resource ID (0–5) to its Token-2022 mint address.
///
/// One `ResourceMintInfo` PDA exists per resource type.
/// Derived with seeds `["resource_mint", resource_id]`.
#[account]
pub struct ResourceMintInfo {
    /// Resource type index: 0=Wood, 1=Iron, 2=Gold, 3=Leather, 4=Stone, 5=Diamond.
    pub resource_id: u8,
    /// The Token-2022 mint public key for this resource.
    pub mint: Pubkey,
    /// PDA bump seed.
    pub bump: u8,
}

impl ResourceMintInfo {
    /// Account size: 8 (discriminator) + 1 (resource_id) + 32 (mint) + 1 (bump).
    pub const SIZE: usize = 8 + 1 + 32 + 1;
}
