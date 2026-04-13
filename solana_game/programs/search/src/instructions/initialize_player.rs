use anchor_lang::prelude::*;
use game_shared::PLAYER_SEED;
use crate::state::Player;

pub fn handler(ctx: Context<InitializePlayer>) -> Result<()> {
    let player = &mut ctx.accounts.player;
    player.owner                 = ctx.accounts.owner.key();
    player.last_search_timestamp = 0;
    player.bump                  = ctx.bumps.player;
    msg!("Player initialised for {}", ctx.accounts.owner.key());
    Ok(())
}

#[derive(Accounts)]
pub struct InitializePlayer<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + Player::INIT_SPACE,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump
    )]
    pub player: Account<'info, Player>,

    pub system_program: Program<'info, System>,
}
