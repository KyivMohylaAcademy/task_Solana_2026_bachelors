//! Instruction: Mint MagicToken to a player's token account.
//!
//! Called **exclusively** via CPI from the `marketplace` program's `sell_item`
//! instruction. Direct invocation is rejected by verifying the calling program
//! against `MagicTokenAuthority.authorized_minter` using the Instructions sysvar.
//!
//! When a player sells a crafted NFT item, the marketplace determines the price
//! from `GameConfig.item_prices` and calls this instruction to reward the seller.
//!
//! The `MagicTokenAuthority` PDA signs the Token-2022 `MintTo` as the mint authority.
//! The mint address is validated against the one stored in the authority account.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::sysvar::instructions as ix_sysvar;
use anchor_spl::token_2022::{self, Token2022, MintTo};
use anchor_spl::token_interface::{Mint, TokenAccount};

use crate::{
    constants::MAGIC_TOKEN_AUTHORITY_SEED,
    errors::MagicTokenError,
    state::MagicTokenAuthority,
};

/// Handler: verifies the caller is the authorized minter (marketplace), then
/// mints `amount` MagicToken using the PDA as mint authority.
pub fn mint_magic_token_handler(ctx: Context<MintMagicToken>, amount: u64) -> Result<()> {
    // === CPI CALLER VERIFICATION ===
    // The Instructions sysvar exposes the top-level instruction that triggered
    // this execution. When called via CPI from marketplace, the top-level
    // instruction's program_id is the marketplace program. When called directly,
    // it is the magic_token program itself — which will be rejected.
    let ix_sysvar_info = &ctx.accounts.instructions_sysvar;
    let current_index = ix_sysvar::load_current_index_checked(ix_sysvar_info)
        .map_err(|_| error!(MagicTokenError::Unauthorized))?;
    let current_ix = ix_sysvar::load_instruction_at_checked(
        current_index as usize,
        ix_sysvar_info,
    )
    .map_err(|_| error!(MagicTokenError::Unauthorized))?;

    require!(
        current_ix.program_id == ctx.accounts.magic_authority.authorized_minter,
        MagicTokenError::Unauthorized
    );

    require!(amount > 0, MagicTokenError::InvalidAmount);

    // Reconstruct PDA signer seeds for MagicTokenAuthority
    let seeds = &[
        MAGIC_TOKEN_AUTHORITY_SEED,
        &[ctx.accounts.magic_authority.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    // CPI to Token-2022: mint tokens with PDA as authority
    let cpi_accounts = MintTo {
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.player_token_account.to_account_info(),
        authority: ctx.accounts.magic_authority.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds);
    token_2022::mint_to(cpi_ctx, amount)?;

    Ok(())
}

/// Accounts required by `mint_magic_token`.
#[derive(Accounts)]
pub struct MintMagicToken<'info> {
    /// MagicTokenAuthority PDA — verified by seed derivation.
    /// Acts as the mint authority for the MagicToken mint.
    #[account(
        seeds = [MAGIC_TOKEN_AUTHORITY_SEED],
        bump = magic_authority.bump,
    )]
    pub magic_authority: Account<'info, MagicTokenAuthority>,

    /// The MagicToken Token-2022 mint. Constraint ensures it matches
    /// the mint stored in the authority (prevents minting to a wrong token).
    #[account(
        mut,
        constraint = mint.key() == magic_authority.mint @ MagicTokenError::InvalidMint,
    )]
    pub mint: InterfaceAccount<'info, Mint>,

    /// Player's Token-2022 associated token account that receives the minted tokens.
    #[account(mut)]
    pub player_token_account: InterfaceAccount<'info, TokenAccount>,

    /// Token-2022 program for the MintTo CPI.
    pub token_program: Program<'info, Token2022>,

    /// Instructions sysvar — used to verify that this instruction was invoked
    /// via CPI from the authorized minter program (marketplace).
    /// CHECK: Address is constrained to the Instructions sysvar ID.
    #[account(address = ix_sysvar::ID)]
    pub instructions_sysvar: AccountInfo<'info>,
}
