use anchor_lang::prelude::*;

use crate::constants::CONFIG_SEED;
use crate::helpers::ensure_prices_valid;
use crate::state::GameConfig;

#[derive(Accounts)]
pub struct UpdateItemPrices<'info> {
    #[account(
        mut,
        seeds = [CONFIG_SEED],
        bump = game_config.bump,
        has_one = admin
    )]
    pub game_config: Account<'info, GameConfig>,
    pub admin: Signer<'info>,
}

pub fn handler(
    ctx: Context<UpdateItemPrices>,
    updated: [u64; 4],
) -> Result<()> {
    ensure_prices_valid(&updated)?;
    ctx.accounts.game_config.item_prices = updated;
    Ok(())
}