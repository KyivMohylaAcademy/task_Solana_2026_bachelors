use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("2TLQQzxvsbNCSFL847pXGog5VYvQ9kvZVkSW25cKcQsA");

#[program]
pub mod search {
    use super::*;

    pub fn init_player(ctx: Context<InitPlayer>) -> Result<()> {
        instructions::init_player::handler(ctx)
    }

    pub fn search_resources<'info>(
        ctx: Context<'_, '_, '_, 'info, SearchResources<'info>>,
    ) -> Result<()> {
        instructions::search_resources::handler(ctx)
    }
}
