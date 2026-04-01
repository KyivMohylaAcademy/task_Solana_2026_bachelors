//! Instruction: Register a new player by creating their Player PDA.
//!
//! Each player gets a unique PDA derived from `["player", owner_pubkey]`.
//! The `last_search_timestamp` is initialized to 0, meaning the player
//! can perform their first search immediately without waiting for the cooldown.

use anchor_lang::prelude::*;

use crate::{
    constants::PLAYER_SEED,
    state::Player,
};

/// Handler: creates the Player PDA with owner set and timestamp at 0.
pub fn initialize_player_handler(ctx: Context<InitializePlayer>) -> Result<()> {
    let player = &mut ctx.accounts.player;
    player.owner = ctx.accounts.owner.key();
    // Timestamp 0 means "never searched" — the first search skips the cooldown check
    player.last_search_timestamp = 0;
    player.bump = ctx.bumps.player;
    Ok(())
}

/// Accounts required by `initialize_player`.
#[derive(Accounts)]
pub struct InitializePlayer<'info> {
    /// The Player PDA to create. Seeds: `["player", owner_pubkey]`.
    /// `init` allocates the account; `payer = owner` funds the rent.
    #[account(
        init,
        payer = owner,
        space = Player::SIZE,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump,
    )]
    pub player: Account<'info, Player>,

    /// The player registering. Must be a `Signer` — ensures only the actual wallet
    /// owner can create their player account (owner check).
    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}
