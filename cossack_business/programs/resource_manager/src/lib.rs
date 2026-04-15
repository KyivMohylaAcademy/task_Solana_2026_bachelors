use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod helpers;
pub mod instructions;
pub mod state;

use instructions::{
    consume_resources::*,
    distribute_resources::*,
    init_game_state::*,
    move_resource::*,
    set_prices::*,
};
declare_id!("GRLLYPUWKNLuSZP5YXBRgnSesshB4jV8UxYQAUrTrcwZ");

#[program]
pub mod resource_manager {
    use super::*;

    pub fn init_game_state(
        ctx: Context<InitializeGame>,
        resource_list: [Pubkey; 6],
        magic_mint: Pubkey,
        prices: [u64; 4],
    ) -> Result<()> {
        instructions::init_game_state::handler(ctx, resource_list, magic_mint, prices)
    }

    pub fn set_prices(
        ctx: Context<UpdateItemPrices>,
        updated: [u64; 4],
    ) -> Result<()> {
        instructions::set_prices::handler(ctx, updated)
    }

    pub fn distribute_resources<'info>(
        ctx: Context<'_, '_, 'info, 'info, MintResources<'info>>,
        values: [u64; 6],
    ) -> Result<()> {
        instructions::distribute_resources::handler(ctx, values)
    }

    pub fn consume_resources<'info>(
        ctx: Context<'_, '_, 'info, 'info, BurnResources<'info>>,
        values: [u64; 6],
    ) -> Result<()> {
        instructions::consume_resources::handler(ctx, values)
    }

    pub fn move_resource(
        ctx: Context<TransferResource>,
        idx: u8,
        qty: u64,
    ) -> Result<()> {
        instructions::move_resource::handler(ctx, idx, qty)
    }
}