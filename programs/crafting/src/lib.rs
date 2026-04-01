//! # Crafting Program
//!
//! Allows players to craft NFT items by consuming resources according to recipes.
//! This program orchestrates two cross-program invocations (CPIs):
//!
//! 1. **Burn resources** — calls `resource_manager::burn_resource` for each resource
//!    required by the recipe (via `remaining_accounts`).
//! 2. **Create item NFT** — calls `item_nft::create_item` to mint a new NFT and
//!    attach Metaplex metadata.
//!
//! ## Recipes (defined in constants)
//! Each item type (0–3) has a fixed recipe specifying quantities of 6 resource types:
//! - 0: Cossack Saber  — 1 Wood + 3 Iron + 1 Leather
//! - 1: Elder's Staff   — 2 Wood + 1 Gold + 1 Diamond
//! - 2: Charakternyk Armor — 2 Iron + 1 Gold + 4 Leather
//! - 3: Battle Bracelet — 4 Iron + 2 Gold + 2 Diamond
//!
//! ## remaining_accounts Pattern
//! Resources to burn are passed via `remaining_accounts` as pairs of `[mint, player_ATA]`.
//! Only non-zero recipe ingredients are included (e.g., Cossack Saber needs 3 pairs
//! for Wood, Iron, and Leather — 6 AccountInfos total).
//!
//! ## Security
//! The player must be a `Signer` — ensuring they authorize the resource burn
//! and item creation (owner check).

use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;

use instructions::*;

declare_id!("7uAUfNHuKDzpsQFshUbj8krBv9EmYB7ew9vHktgroycb");

#[program]
pub mod crafting {
    use super::*;

    /// Crafts an NFT item by burning resources and minting a new NFT.
    /// `item_type` (0–3) selects the recipe; `uri` is the metadata URI for the NFT.
    /// Resource mints and player ATAs are passed via `remaining_accounts`.
    pub fn craft_item<'info>(
        ctx: Context<'_, '_, 'info, 'info, CraftItem<'info>>,
        item_type: u8,
        uri: String,
    ) -> Result<()> {
        instructions::craft_item::craft_item_handler(ctx, item_type, uri)
    }
}
