use anchor_lang::prelude::*;

use crate::constants::PLAYER_SEED;
use crate::state::PlayerState;

pub fn handler(ctx: Context<InitPlayer>) -> Result<()> {
    let p = &mut ctx.accounts.player_state;
    p.owner = ctx.accounts.owner.key();
    p.last_search_timestamp = 0;
    p.bump = ctx.bumps.player_state;
    Ok(())
}

#[derive(Accounts)]
pub struct InitPlayer<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + PlayerState::LEN,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump
    )]
    pub player_state: Account<'info, PlayerState>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}