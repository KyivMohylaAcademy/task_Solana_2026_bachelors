//! Global authority PDA for the Item NFT program.

use anchor_lang::prelude::*;

/// Singleton PDA that acts as the mint authority for all item NFT mints.
///
/// Derived with seed `"item_nft_authority"`. Signs `MintTo` and Metaplex
/// `CreateMetadataAccountsV3` CPIs when creating new items.
#[account]
pub struct ItemNftAuthority {
    /// Admin who initialized this authority.
    pub admin: Pubkey,
    /// PDA bump seed for deterministic signing.
    pub bump: u8,
}

impl ItemNftAuthority {
    /// Account size: 8 (discriminator) + 32 (admin) + 1 (bump).
    pub const SIZE: usize = 8 + 32 + 1;
}
