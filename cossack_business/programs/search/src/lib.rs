use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("BK63gGhwTFaDm7GUhL9cVjaXErTiMMuSJNdmVCXtm6JA");

#[program]
pub mod search {
    use super::*;

    /// Creates a player state account.
    pub fn init_player(ctx: Context<InitPlayer>) -> Result<()> {
        instructions::init_player::handler(ctx)
    }

    /// Executes pseudo-random resource search with cooldown enforcement.
    pub fn search_resources<'info>(
        ctx: Context<'_, '_, '_, 'info, SearchResources<'info>>,
    ) -> Result<()> {
        instructions::search_resources::handler(ctx)
    }
}