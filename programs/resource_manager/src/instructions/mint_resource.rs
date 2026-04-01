//! Instruction: Mint resource tokens to a player's associated token account.
//!
//! This instruction is designed to be called via CPI from the `search` program
//! when a player discovers resources. The `ResourceAuthority` PDA signs the
//! Token-2022 `MintTo` instruction using PDA-derived signer seeds.
//!
//! The outer `search_resources` instruction already verifies the player's signature
//! and enforces the 60-second cooldown, so this instruction does not duplicate
//! those checks.

use anchor_lang::prelude::*;
use anchor_spl::token_2022::{self, Token2022, MintTo};
use anchor_spl::token_interface::{Mint, TokenAccount};

use crate::{
    constants::RESOURCE_AUTHORITY_SEED,
    errors::ResourceManagerError,
    state::ResourceAuthority,
};

/// Handler: mints `amount` tokens using the ResourceAuthority PDA as the mint authority.
pub fn mint_resource_handler(ctx: Context<MintResource>, amount: u64) -> Result<()> {
    require!(amount > 0, ResourceManagerError::InvalidAmount);

    // Reconstruct PDA signer seeds for the ResourceAuthority
    let seeds = &[
        RESOURCE_AUTHORITY_SEED,
        &[ctx.accounts.resource_authority.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    // CPI to Token-2022: mint tokens with PDA as authority
    let cpi_accounts = MintTo {
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.player_token_account.to_account_info(),
        authority: ctx.accounts.resource_authority.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds);
    token_2022::mint_to(cpi_ctx, amount)?;

    Ok(())
}

/// Accounts required by `mint_resource`.
#[derive(Accounts)]
pub struct MintResource<'info> {
    /// ResourceAuthority PDA — acts as the mint authority for all resource mints.
    /// Verified by seed derivation to prevent spoofing.
    #[account(
        seeds = [RESOURCE_AUTHORITY_SEED],
        bump = resource_authority.bump,
    )]
    pub resource_authority: Account<'info, ResourceAuthority>,

    /// The Token-2022 mint to issue tokens from. Must have ResourceAuthority as its mint authority.
    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,

    /// Player's associated token account (Token-2022) that receives the minted tokens.
    #[account(mut)]
    pub player_token_account: InterfaceAccount<'info, TokenAccount>,

    /// Token-2022 program for the `MintTo` CPI.
    pub token_program: Program<'info, Token2022>,
}
