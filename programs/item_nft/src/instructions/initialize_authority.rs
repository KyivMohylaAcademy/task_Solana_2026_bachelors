//! Instruction: Initialize the singleton ItemNftAuthority PDA.
//!
//! Called once during setup. Creates the PDA that will serve as the mint authority
//! for all item NFT mints and as the update authority for Metaplex metadata.

use anchor_lang::prelude::*;

use crate::{
    constants::ITEM_NFT_AUTHORITY_SEED,
    state::ItemNftAuthority,
};

/// Handler: stores admin pubkey and PDA bump in the newly created authority account.
pub fn initialize_authority_handler(ctx: Context<InitializeItemAuthority>) -> Result<()> {
    let authority = &mut ctx.accounts.item_authority;
    authority.admin = ctx.accounts.admin.key();
    authority.bump = ctx.bumps.item_authority;
    Ok(())
}

/// Accounts required by `initialize_authority`.
#[derive(Accounts)]
pub struct InitializeItemAuthority<'info> {
    /// The ItemNftAuthority PDA to create. Derived from seed `"item_nft_authority"`.
    #[account(
        init,
        payer = admin,
        space = ItemNftAuthority::SIZE,
        seeds = [ITEM_NFT_AUTHORITY_SEED],
        bump,
    )]
    pub item_authority: Account<'info, ItemNftAuthority>,

    /// Admin who pays for creation and is recorded as the authority owner.
    /// Must be a `Signer` (owner check).
    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}
