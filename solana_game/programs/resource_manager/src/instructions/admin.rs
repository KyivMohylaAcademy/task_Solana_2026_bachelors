use anchor_lang::prelude::*;
use game_shared::{GAME_CONFIG_SEED, ItemType};
use crate::state::GameConfig;

pub fn register_programs(
    ctx: Context<AdminAction>,
    search_program: Pubkey,
    crafting_program: Pubkey,
    marketplace_program: Pubkey,
) -> Result<()> {
    crate::assert_admin(&ctx.accounts.game_config, &ctx.accounts.admin.key())?;
    let cfg = &mut ctx.accounts.game_config;
    cfg.search_program      = search_program;
    cfg.crafting_program    = crafting_program;
    cfg.marketplace_program = marketplace_program;

    Ok(())
}

pub fn update_item_prices(
    ctx: Context<AdminAction>,
    prices: [u64; ItemType::COUNT],
) -> Result<()> {
    crate::assert_admin(&ctx.accounts.game_config, &ctx.accounts.admin.key())?;
    ctx.accounts.game_config.item_prices = prices;

    Ok(())
}

#[derive(Accounts)]
pub struct AdminAction<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [GAME_CONFIG_SEED],
        bump  = game_config.bump,
    )]
    pub game_config: Account<'info, GameConfig>,
}
