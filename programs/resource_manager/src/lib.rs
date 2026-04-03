use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("FwRhimCPgRKjDSJ9io1r9r4AMGeXUdfzZqoqdYyjZpSt");

#[program]
pub mod resource_manager {
    use super::*;

    pub fn initialize_game(ctx: Context<InitializeGame>, item_prices: [u64; 4]) -> Result<()> {
        instructions::initialize_game::handler(ctx, item_prices)
    }

    pub fn mint_resource_via_search(
        ctx: Context<MintResourceViaSearch>,
        resource_type: u8,
        amount: u64,
    ) -> Result<()> {
        instructions::mint_resource_via_search::handler(ctx, resource_type, amount)
    }

    pub fn burn_resource_via_crafting(
        ctx: Context<BurnResourceViaCrafting>,
        resource_type: u8,
        amount: u64,
    ) -> Result<()> {
        instructions::burn_resource_via_crafting::handler(ctx, resource_type, amount)
    }
}
