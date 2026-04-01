//! Instruction: Initialize on-chain metadata for the MagicToken mint.
//!
//! Uses the Token-2022 metadata interface to write name, symbol, and URI
//! directly into the mint account (via the MetadataPointer extension).
//! The `MagicTokenAuthority` PDA signs as both the update authority and mint authority.

use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;

use crate::{
    constants::MAGIC_TOKEN_AUTHORITY_SEED,
    errors::MagicTokenError,
    state::MagicTokenAuthority,
};

/// Handler: constructs the metadata-initialize instruction and invokes it
/// with the MagicTokenAuthority PDA as the signer.
pub fn initialize_metadata_handler(
    ctx: Context<InitializeMetadata>,
    name: String,
    symbol: String,
    uri: String,
) -> Result<()> {
    // Build PDA signer seeds for MagicTokenAuthority
    let seeds = &[
        MAGIC_TOKEN_AUTHORITY_SEED,
        &[ctx.accounts.magic_authority.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    // Token-2022 metadata initialize: PDA is both the update authority and mint authority
    let init_ix = spl_token_metadata_interface::instruction::initialize(
        &spl_token_2022::id(),
        &ctx.accounts.mint.key(),
        &ctx.accounts.magic_authority.key(),
        &ctx.accounts.mint.key(),
        &ctx.accounts.magic_authority.key(),
        name,
        symbol,
        uri,
    );
    anchor_lang::solana_program::program::invoke_signed(
        &init_ix,
        &[
            ctx.accounts.mint.to_account_info(),
            ctx.accounts.magic_authority.to_account_info(),
        ],
        signer_seeds,
    )?;

    Ok(())
}

/// Accounts required by `initialize_metadata`.
#[derive(Accounts)]
pub struct InitializeMetadata<'info> {
    /// MagicTokenAuthority PDA — verified by seeds. `has_one = mint` ensures
    /// the provided mint matches the one stored during `initialize_authority`.
    #[account(
        seeds = [MAGIC_TOKEN_AUTHORITY_SEED],
        bump = magic_authority.bump,
        has_one = mint @ MagicTokenError::InvalidMint,
    )]
    pub magic_authority: Account<'info, MagicTokenAuthority>,

    /// CHECK: Validated via `has_one` constraint on `magic_authority`.
    /// Must be the same mint registered during initialization.
    #[account(mut)]
    pub mint: AccountInfo<'info>,

    /// Admin signer — must match `magic_authority.admin` (owner check).
    /// Only the original admin can initialize metadata.
    #[account(
        constraint = admin.key() == magic_authority.admin @ MagicTokenError::Unauthorized,
    )]
    pub admin: Signer<'info>,

    pub token_program: Program<'info, Token2022>,
}
