//! Instruction: Burn resource tokens from a player's token account.
//!
//! Called via CPI from the `crafting` program when resources are consumed to
//! craft an NFT item. The player must be a `Signer` — this is the owner check
//! that ensures only the token owner can authorize burning their resources.

use anchor_lang::prelude::*;
use anchor_spl::token_2022::{self, Token2022, Burn};
use anchor_spl::token_interface::{Mint, TokenAccount};

use crate::{
    constants::RESOURCE_AUTHORITY_SEED,
    errors::ResourceManagerError,
    state::ResourceAuthority,
};

/// Handler: burns `amount` tokens. The player signs as the token owner authority.
pub fn burn_resource_handler(ctx: Context<BurnResource>, amount: u64) -> Result<()> {
    require!(amount > 0, ResourceManagerError::InvalidAmount);

    // CPI to Token-2022: burn tokens with player as the authority (owner of the tokens)
    let cpi_accounts = Burn {
        mint: ctx.accounts.mint.to_account_info(),
        from: ctx.accounts.player_token_account.to_account_info(),
        authority: ctx.accounts.player.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    token_2022::burn(cpi_ctx, amount)?;

    Ok(())
}

/// Accounts required by `burn_resource`.
#[derive(Accounts)]
pub struct BurnResource<'info> {
    /// ResourceAuthority PDA — verified by seeds to confirm we are in the right program context.
    #[account(
        seeds = [RESOURCE_AUTHORITY_SEED],
        bump = resource_authority.bump,
    )]
    pub resource_authority: Account<'info, ResourceAuthority>,

    /// The Token-2022 mint whose supply is being reduced.
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,

    /// Player's token account from which tokens are burned.
    #[account(mut)]
    pub player_token_account: InterfaceAccount<'info, TokenAccount>,

    /// Player who owns the tokens — must be a `Signer` (owner check).
    /// Token-2022 Burn requires the token owner's signature as authority.
    pub player: Signer<'info>,

    /// Token-2022 program for the Burn CPI.
    pub token_program: Program<'info, Token2022>,
}
