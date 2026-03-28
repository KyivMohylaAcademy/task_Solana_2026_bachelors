use anchor_lang::prelude::*;

use crate::state::*;

/// Реєструє нового гравця створенням його PDA-акаунта `Player`.
pub fn handler(ctx: Context<RegisterPlayer>) -> Result<()> {
    let player = &mut ctx.accounts.player;
    player.owner = ctx.accounts.owner.key();
    player.last_search_timestamp = 0;
    player.bump = ctx.bumps.player;

    msg!("Player registered: {}", ctx.accounts.owner.key());
    Ok(())
}

/// Акаунти інструкції `register_player`.
#[derive(Accounts)]
pub struct RegisterPlayer<'info> {
    /// Гаманець гравця, який підписує транзакцію та оплачує створення акаунта.
    #[account(mut)]
    pub owner: Signer<'info>,

    /// PDA гравця, що виводиться з публічного ключа власника.
    #[account(
        init,
        payer = owner,
        space = 8 + Player::INIT_SPACE,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump
    )]
    pub player: Account<'info, Player>,

    /// Системна програма, потрібна для створення акаунтів.
    pub system_program: Program<'info, System>,
}
