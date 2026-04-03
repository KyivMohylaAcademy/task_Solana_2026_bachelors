use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("5MHy1p3EFXXQXvJjBeqJfSVwKzi2qnGCVKkV3vBYt1d7");

#[program]
pub mod item_nft {
    use super::*;

    pub fn mint_item_via_crafting(
        ctx: Context<MintItemViaCrafting>,
        item_type: u8,
    ) -> Result<()> {
        instructions::mint_item_via_crafting::handler(ctx, item_type)
    }

    pub fn burn_item_via_marketplace(ctx: Context<BurnItemViaMarketplace>) -> Result<()> {
        instructions::burn_item_via_marketplace::handler(ctx)
    }

    pub fn transfer_item(ctx: Context<TransferItem>) -> Result<()> {
        instructions::transfer_item::handler(ctx)
    }

    pub fn transfer_item_via_marketplace(
        ctx: Context<TransferItemViaMarketplace>,
    ) -> Result<()> {
        instructions::transfer_item_via_marketplace::handler(ctx)
    }
}
