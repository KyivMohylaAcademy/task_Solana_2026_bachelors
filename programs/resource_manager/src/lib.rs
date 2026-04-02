use anchor_lang::prelude::*;
pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;
pub use instructions::*;
pub use state::*;
declare_id!("FBF1oqkiWKFeANS37ndSjWUxn2ShQXbx1VGtr4vCNLy4");

#[program]
pub mod resource_manager {
    use super::*;

    pub fn initialize_game(
        ctx: Context<InitializeGame>,
        item_prices: [u64; 4],
    ) -> Result<()> {
        instructions::initialize_game::handler(ctx, item_prices)
    }

    pub fn mint_resource(
        ctx: Context<MintResource>,
        resource_type: u8,
        amount: u64,
    ) -> Result<()> {
        instructions::mint_resource::mint_resource_handler(ctx, resource_type, amount)
    }

    pub fn burn_resource(
        ctx: Context<BurnResource>,
        resource_type: u8,
        amount: u64,
    ) -> Result<()> {
        instructions::burn_resource::burn_resource_handler(ctx, resource_type, amount)
    }

    pub fn mint_resource_by_search(
        ctx: Context<MintResourceBySearch>,
        resource_type: u8,
        amount: u64,
    ) -> Result<()> {
        instructions::mint_resource_by_search::mint_resource_by_search_handler(ctx, resource_type, amount)
    }

    
}