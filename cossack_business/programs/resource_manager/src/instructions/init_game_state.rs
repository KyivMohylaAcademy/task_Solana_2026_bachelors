use anchor_lang::prelude::*;

use crate::constants::CONFIG_SEED;
use crate::helpers::ensure_prices_valid;
use crate::state::GameConfig;

#[derive(Accounts)]
pub struct InitializeGame<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + GameConfig::LEN,
        seeds = [CONFIG_SEED],
        bump
    )]
    pub game_config: Account<'info, GameConfig>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<InitializeGame>,
    resource_list: [Pubkey; 6],
    magic_mint: Pubkey,
    prices: [u64; 4],
) -> Result<()> {
    ensure_prices_valid(&prices)?;

    let cfg = &mut ctx.accounts.game_config;
    cfg.admin = ctx.accounts.admin.key();
    cfg.resource_mints = resource_list;
    cfg.magic_token_mint = magic_mint;
    cfg.item_prices = prices;
    cfg.bump = ctx.bumps.game_config;

    Ok(())
}