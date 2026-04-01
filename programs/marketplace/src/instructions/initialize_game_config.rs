//! Instruction: Initialize the GameConfig PDA with economic parameters.
//!
//! Called once during game setup. Stores all the data the marketplace needs:
//! resource mint addresses, MagicToken mint, and item prices.

use anchor_lang::prelude::*;

use crate::{
    constants::GAME_CONFIG_SEED,
    state::GameConfig,
};

/// Handler: populates all GameConfig fields from the instruction arguments.
pub fn initialize_game_config_handler(
    ctx: Context<InitializeGameConfig>,
    resource_mints: [Pubkey; 6],
    magic_token_mint: Pubkey,
    item_prices: [u64; 4],
) -> Result<()> {
    let config = &mut ctx.accounts.game_config;
    config.admin = ctx.accounts.admin.key();
    config.resource_mints = resource_mints;
    config.magic_token_mint = magic_token_mint;
    config.item_prices = item_prices;
    config.bump = ctx.bumps.game_config;
    Ok(())
}

/// Accounts required by `initialize_game_config`.
#[derive(Accounts)]
pub struct InitializeGameConfig<'info> {
    /// GameConfig PDA to create. Derived from seed `"game_config"`.
    #[account(
        init,
        payer = admin,
        space = GameConfig::SIZE,
        seeds = [GAME_CONFIG_SEED],
        bump,
    )]
    pub game_config: Account<'info, GameConfig>,

    /// Admin who sets up the game config — must be a `Signer` (owner check).
    /// Pays for the account rent.
    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}
