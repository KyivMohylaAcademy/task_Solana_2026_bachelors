use anchor_lang::prelude::*;
use crate::constants::seeds::PLAYER_SEED;
use crate::state::Player;
pub fn initialize_player_handler(ctx: Context<InitializePlayer>) -> Result<()> {
    let player = &mut ctx.accounts.player;

    player.owner = ctx.accounts.owner.key();
    player.last_search_timestamp = 0;
    player.last_rolls = [0; 3];
    player.pending_rewards = false;
    player.claim_mask = 0;
    player.bump = ctx.bumps.player;

    Ok(())
}

#[derive(Accounts)]
pub struct InitializePlayer<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Player::INIT_SPACE,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump
    )]
    pub player: Account<'info, Player>,

    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}