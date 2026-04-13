use anchor_lang::prelude::*;
use game_shared::{DEFAULT_ITEM_PRICES, GAME_CONFIG_SEED};
use crate::state::GameConfig;

pub fn handler(ctx: Context<InitializeGame>) -> Result<()> {
    let cfg = &mut ctx.accounts.game_config;
    cfg.admin               = ctx.accounts.admin.key();
    cfg.resource_mints      = [Pubkey::default(); game_shared::ResourceType::COUNT];
    cfg.magic_token_mint    = Pubkey::default();
    cfg.item_prices         = DEFAULT_ITEM_PRICES;
    cfg.search_program      = Pubkey::default();
    cfg.crafting_program    = Pubkey::default();
    cfg.marketplace_program = Pubkey::default();
    cfg.bump                = ctx.bumps.game_config;
    msg!("GameConfig initialised");

    Ok(())
}

#[derive(Accounts)]
pub struct InitializeGame<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = 8 + GameConfig::INIT_SPACE,
        seeds = [GAME_CONFIG_SEED],
        bump,
    )]
    pub game_config: Account<'info, GameConfig>,

    pub system_program: Program<'info, System>,
}
