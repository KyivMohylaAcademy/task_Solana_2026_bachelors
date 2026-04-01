//! # Resource Manager Program
//!
//! Manages 6 types of SPL Token-2022 fungible resources used in the "Cossack Business" game:
//! Wood, Iron, Gold, Leather, Stone, Diamond.
//!
//! ## Responsibilities
//! - Creates and registers Token-2022 mints for each resource type (with on-chain metadata).
//! - Mints resources to players (called via CPI from the `search` program).
//! - Burns resources from players (called via CPI from the `crafting` program).
//!
//! ## PDA Architecture
//! - `ResourceAuthority` PDA (seed: `"resource_authority"`) — acts as the mint authority
//!   for all 6 resource Token-2022 mints. Only this PDA can mint new tokens.
//! - `ResourceMintInfo` PDA (seed: `"resource_mint" + [resource_id]`) — on-chain registry
//!   linking each resource ID (0–5) to its Token-2022 mint address.
//!
//! ## Security
//! - `initialize_authority` and `create_resource_mint` require admin `Signer`.
//! - `burn_resource` requires the player (token owner) as `Signer`.
//! - `mint_resource` is designed to be called via CPI from the `search` program;
//!   the PDA-based mint authority ensures only this program can authorize minting.

use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

pub use constants::*;
pub use state::*;

use instructions::*;

declare_id!("8zAmJASqebv6CERevB3KqDZc6vyDvCDqRG5wSV7EZ3cb");

#[program]
pub mod resource_manager {
    use super::*;

    /// Creates the global `ResourceAuthority` PDA that serves as the mint authority
    /// for all resource Token-2022 mints. Must be called once during initial setup.
    pub fn initialize_authority(ctx: Context<InitializeAuthority>) -> Result<()> {
        instructions::initialize_authority::initialize_authority_handler(ctx)
    }

    /// Registers a new Token-2022 mint for a specific resource type (0–5).
    /// The mint must be pre-created client-side with the MetadataPointer extension.
    /// This instruction attaches on-chain metadata (name, symbol, URI) via
    /// the Token-2022 metadata interface and records the mint in a `ResourceMintInfo` PDA.
    pub fn create_resource_mint(
        ctx: Context<CreateResourceMint>,
        resource_id: u8,
        name: String,
        symbol: String,
        uri: String,
    ) -> Result<()> {
        instructions::create_resource_mint::create_resource_mint_handler(ctx, resource_id, name, symbol, uri)
    }

    /// Mints `amount` resource tokens to a player's Token-2022 associated token account.
    /// Uses the `ResourceAuthority` PDA as the mint authority (signed via PDA seeds).
    /// Called via CPI from the `search` program when a player discovers resources.
    pub fn mint_resource(ctx: Context<MintResource>, amount: u64) -> Result<()> {
        instructions::mint_resource::mint_resource_handler(ctx, amount)
    }

    /// Burns `amount` resource tokens from a player's token account.
    /// Requires the player as `Signer` (owner of the tokens).
    /// Called via CPI from the `crafting` program when resources are consumed in a recipe.
    pub fn burn_resource(ctx: Context<BurnResource>, amount: u64) -> Result<()> {
        instructions::burn_resource::burn_resource_handler(ctx, amount)
    }
}
