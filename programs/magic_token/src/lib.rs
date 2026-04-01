use anchor_lang::prelude::*;
pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;
pub use instructions::*;
pub use state::*;
declare_id!("BdKxvKMUpwL7Te2NbwVazkatyGUdzqmT9XuuDEhwqYb2");

#[program]
pub mod magic_token {
    use super::*;

    pub fn initialize_magic_token(ctx: Context<InitializeMagicToken>) -> Result<()> {
        instructions::initialize_magic_token::initialize_magic_token_handler(ctx)
    }

    pub fn mint_magic_reward(ctx: Context<MintMagicReward>, amount: u64) -> Result<()> {
        instructions::mint_magic_reward::mint_magic_reward_handler(ctx, amount)
    }
}