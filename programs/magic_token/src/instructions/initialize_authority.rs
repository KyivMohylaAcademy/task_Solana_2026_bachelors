//! Instruction: Initialize the MagicTokenAuthority PDA.
//!
//! Called once during setup after the Token-2022 mint is created client-side
//! with the MetadataPointer extension and MagicTokenAuthority set as the mint authority.

use anchor_lang::prelude::*;

use crate::{
    constants::MAGIC_TOKEN_AUTHORITY_SEED,
    state::MagicTokenAuthority,
};

/// Handler: records admin, mint address, authorized minter program, and PDA bump.
pub fn initialize_authority_handler(
    ctx: Context<InitializeMagicAuthority>,
    authorized_minter: Pubkey,
) -> Result<()> {
    let authority = &mut ctx.accounts.magic_authority;
    authority.admin = ctx.accounts.admin.key();
    authority.mint = ctx.accounts.mint.key();
    authority.authorized_minter = authorized_minter;
    authority.bump = ctx.bumps.magic_authority;
    Ok(())
}

/// Accounts required by `initialize_authority`.
#[derive(Accounts)]
pub struct InitializeMagicAuthority<'info> {
    /// The MagicTokenAuthority PDA to create. Derived from seed `"magic_token_authority"`.
    #[account(
        init,
        payer = admin,
        space = MagicTokenAuthority::SIZE,
        seeds = [MAGIC_TOKEN_AUTHORITY_SEED],
        bump,
    )]
    pub magic_authority: Account<'info, MagicTokenAuthority>,

    /// CHECK: Token-2022 mint pre-created by the client with MetadataPointer extension.
    /// Its address is stored in the authority for later validation.
    #[account(mut)]
    pub mint: AccountInfo<'info>,

    /// Admin who pays for account creation and is recorded as the authority owner.
    /// Must be a `Signer` — enforces the owner-check requirement.
    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}
