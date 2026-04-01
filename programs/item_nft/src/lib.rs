//! # Item NFT Program
//!
//! Manages craftable NFT items in the "Cossack Business" game. Each item is a
//! standard SPL Token (not Token-2022) with supply=1 and Metaplex metadata attached,
//! making it a non-fungible token (NFT).
//!
//! ## Item Types (0–3)
//! - 0: Cossack Saber  — crafted from 1 Wood + 3 Iron + 1 Leather
//! - 1: Elder's Staff   — crafted from 2 Wood + 1 Gold + 1 Diamond
//! - 2: Charakternyk Armor — crafted from 2 Iron + 1 Gold + 4 Leather
//! - 3: Battle Bracelet — crafted from 4 Iron + 2 Gold + 2 Diamond
//!
//! ## PDA Architecture
//! - `ItemNftAuthority` PDA (seed: `"item_nft_authority"`) — singleton that acts as
//!   the mint authority for all item NFT mints. Signs `MintTo` and metadata CPIs.
//! - `ItemMetadata` PDA (seed: `"item_metadata" + mint`) — per-item record storing
//!   the item type, owner, and mint address. Closed (reclaimed) when the item is burned.
//!
//! ## CPI Flow
//! - `create_item` is called via CPI from the `crafting` program after resources are burned.
//! - `burn_item` is called via CPI from the `marketplace` program when an item is sold.

use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

pub use constants::*;
pub use state::*;

use instructions::*;

declare_id!("9r27oWNUyR2EnGjtsr5zNNYbPNACKrSiFD6hwwav4Y8e");

#[program]
pub mod item_nft {
    use super::*;

    /// Creates the singleton `ItemNftAuthority` PDA. Must be called once during setup.
    pub fn initialize_authority(ctx: Context<InitializeItemAuthority>) -> Result<()> {
        instructions::initialize_authority::initialize_authority_handler(ctx)
    }

    /// Mints a new NFT item: creates a token with supply=1, writes Metaplex metadata,
    /// and records item info in an `ItemMetadata` PDA.
    /// Called via CPI from the `crafting` program.
    pub fn create_item(
        ctx: Context<CreateItem>,
        item_type: u8,
        name: String,
        symbol: String,
        uri: String,
    ) -> Result<()> {
        instructions::create_item::create_item_handler(ctx, item_type, name, symbol, uri)
    }

    /// Burns an NFT item (supply 1 → 0) and closes its `ItemMetadata` PDA,
    /// returning the rent to the owner. Called via CPI from the `marketplace` program.
    pub fn burn_item(ctx: Context<BurnItem>) -> Result<()> {
        instructions::burn_item::burn_item_handler(ctx)
    }
}
