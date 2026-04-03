use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("4Y2EU2aWGKNfRZH5TzabeZcc8dmNELcxQt6SMEgYqLGk");

#[program]
pub mod magic_token {
    use super::*;

    pub fn initialize_magic_token(ctx: Context<InitializeMagicToken>) -> Result<()> {
        instructions::initialize_magic_token::handler(ctx)
    }

    pub fn mint_reward_via_marketplace(
        ctx: Context<MintRewardViaMarketplace>,
        amount: u64,
    ) -> Result<()> {
        instructions::mint_reward_via_marketplace::handler(ctx, amount)
    }
}
