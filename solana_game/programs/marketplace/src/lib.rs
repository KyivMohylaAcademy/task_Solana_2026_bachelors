use anchor_lang::prelude::*;

pub mod state;
pub use state::*;

mod instructions;
use instructions::*;

declare_id!("Gxm5RpJtsZ9jVuALLgGLi3nRTwcTxKoT48Dy9iyX8qWG");

#[program]
pub mod marketplace {
    use super::*;

    /// Escrow an NFT for sale. NFT is transferred to the Listing PDA's ATA.
    pub fn list_item(ctx: Context<ListItem>) -> Result<()> {
        list_item::handler(ctx)
    }

    /// Purchase a listed NFT. NFT goes to buyer; MagicToken minted to seller.
    pub fn buy_item(ctx: Context<BuyItem>) -> Result<()> {
        buy_item::handler(ctx)
    }

    /// Cancel a listing and return the NFT to the seller.
    pub fn delist_item(ctx: Context<DelistItem>) -> Result<()> {
        delist_item::handler(ctx)
    }
}
