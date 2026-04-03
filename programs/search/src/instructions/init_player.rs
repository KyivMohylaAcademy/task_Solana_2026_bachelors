use anchor_lang::prelude::*;
use game_common::PLAYER_SEED;

use crate::state::Player;

/// Accounts required to create a player's search-state PDA.
#[derive(Accounts)]
pub struct InitPlayer<'info> {
    /// Wallet that owns the player state and funds account creation.
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init,
        payer = user,
        seeds = [PLAYER_SEED, user.key().as_ref()],
        bump,
        space = 8 + Player::INIT_SPACE
    )]
    /// Player PDA storing owner and cooldown metadata.
    pub player: Account<'info, Player>,
    /// System program used to allocate the player PDA.
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitPlayer>) -> Result<()> {
    let player = &mut ctx.accounts.player;
    player.owner = ctx.accounts.user.key();
    player.last_search_timestamp = 0;
    player.bump = ctx.bumps.player;
    Ok(())
}
