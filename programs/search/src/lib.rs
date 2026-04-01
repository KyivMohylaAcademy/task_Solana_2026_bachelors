use anchor_lang::prelude::*;
pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;
pub use instructions::*;
pub use state::*;
declare_id!("7g14skS542MdY4hGRcKsG2PxnEXGYVgZM92warZRVpgN");

#[program]
pub mod search {
    use super::*;

    pub fn initialize_player(ctx: Context<InitializePlayer>) -> Result<()> {
        instructions::initialize_player::initialize_player_handler(ctx)
    }

    pub fn search_resources(ctx: Context<SearchResources>) -> Result<()> {
        instructions::search_resources::search_resources_handler(ctx)
    }

    pub fn claim_search_reward(
        ctx: Context<ClaimSearchReward>,
        reward_index: u8,
    ) -> Result<()> {
        instructions::claim_search_reward::claim_search_reward_handler(ctx, reward_index)
    }
}