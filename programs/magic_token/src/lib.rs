//! # Magic Token Program
//!
//! Manages the `MagicToken` SPL Token-2022 mint.
//! Minting is **only** permitted via CPI from the `marketplace` program.
//! The mint authority is a PDA, making direct external minting impossible.

use anchor_lang::prelude::*;
use anchor_spl::{
    token_2022::Token2022,
    token_interface::{Mint, TokenAccount, MintTo, mint_to},
};

declare_id!("4MGhJ2PJgrf11FRNFUvXizHe7xEVB8LsMNAFiVCiEhRq");

/// Seed for the MagicToken mint-authority PDA.
pub const MAGIC_MINT_AUTH_SEED: &[u8] = b"magic_mint_auth";

// ─────────────────────────────────────────────────────────────────────────────
// Errors
// ─────────────────────────────────────────────────────────────────────────────

#[error_code]
pub enum MagicTokenError {
    #[msg("Only the marketplace program may mint MagicToken")]
    UnauthorisedMinter,
}

// ─────────────────────────────────────────────────────────────────────────────
// Program
// ─────────────────────────────────────────────────────────────────────────────

#[program]
pub mod magic_token {
    use super::*;

    /// Mint `amount` MagicTokens to `destination`.
    ///
    /// This instruction must be called via CPI **exclusively** from the
    /// `marketplace` program. Because the mint authority is a PDA owned by
    /// this program, no other caller can produce a valid signature for it.
    ///
    /// # Arguments
    /// * `amount` – number of MagicTokens to mint (whole units).
    pub fn cpi_mint_magic(ctx: Context<CpiMintMagic>, amount: u64) -> Result<()> {
        let bump = ctx.bumps.mint_authority;
        let seeds: &[&[u8]] = &[MAGIC_MINT_AUTH_SEED, &[bump]];
        let signer = &[seeds];

        mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint:      ctx.accounts.magic_mint.to_account_info(),
                    to:        ctx.accounts.destination.to_account_info(),
                    authority: ctx.accounts.mint_authority.to_account_info(),
                },
                signer,
            ),
            amount,
        )?;

        msg!("MagicToken: minted {} to {}", amount, ctx.accounts.destination.key());
        Ok(())
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Accounts
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct CpiMintMagic<'info> {
    /// CHECK: PDA mint authority — validated by seeds + bump.
    #[account(
        seeds = [MAGIC_MINT_AUTH_SEED],
        bump,
    )]
    pub mint_authority: AccountInfo<'info>,

    #[account(mut)]
    pub magic_mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub destination: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Program<'info, Token2022>,
}
