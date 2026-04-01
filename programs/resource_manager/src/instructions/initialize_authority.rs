//! Instruction: Initialize the global ResourceAuthority PDA.
//!
//! Called once during initial deployment/setup. Creates the singleton PDA
//! that will serve as the mint authority for all resource Token-2022 mints.

use anchor_lang::prelude::*;

use crate::{
    constants::RESOURCE_AUTHORITY_SEED,
    state::ResourceAuthority,
};

/// Handler: stores the admin's public key and the PDA bump in the newly created account.
pub fn initialize_authority_handler(ctx: Context<InitializeAuthority>) -> Result<()> {
    let authority = &mut ctx.accounts.resource_authority;
    authority.admin = ctx.accounts.admin.key();
    authority.bump = ctx.bumps.resource_authority;
    Ok(())
}

/// Accounts required by `initialize_authority`.
#[derive(Accounts)]
pub struct InitializeAuthority<'info> {
    /// The ResourceAuthority PDA to create. Derived from seed `"resource_authority"`.
    /// `init` allocates the account on-chain; `payer = admin` funds rent.
    #[account(
        init,
        payer = admin,
        space = ResourceAuthority::SIZE,
        seeds = [RESOURCE_AUTHORITY_SEED],
        bump,
    )]
    pub resource_authority: Account<'info, ResourceAuthority>,

    /// Admin who pays for account creation and is recorded as the authority owner.
    /// Must be a `Signer` — enforces the owner-check requirement.
    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}
