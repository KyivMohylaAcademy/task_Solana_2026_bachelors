use anchor_lang::prelude::*;

pub mod state;
pub use state::*;

mod instructions;
use instructions::*;

declare_id!("DNxm661rhQsmdZZjchAd1bikVgdoTgDg2FGWk34VhZju");

#[program]
pub mod search {
    use super::*;

    /// Create a Player PDA for the signer. Must be called once before searching
    pub fn initialize_player(ctx: Context<InitializePlayer>) -> Result<()> {
        initialize_player::handler(ctx)
    }

    /// Search for resources.
    /// Awards `SEARCH_RESOURCES_PER_CALL` pseudo-random resource tokens if the
    /// cooldown has elapsed.
    pub fn search_resources<'info>(ctx: Context<'info, SearchResources<'info>>) -> Result<()> {
        search_resources::handler(ctx)
    }
}
