use anchor_lang::prelude::*;
use anchor_spl::token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface};
use game_common::{derive_foreign_authority, MAGIC_AUTHORITY_SEED, MARKETPLACE_AUTHORITY_SEED, MARKETPLACE_ID};

use crate::errors::MagicTokenError;

/// Accounts required for `marketplace` to mint MagicToken rewards.
#[derive(Accounts)]
pub struct MintRewardViaMarketplace<'info> {
    /// PDA signer controlled by the marketplace program.
    pub marketplace_authority: Signer<'info>,
    #[account(
        seeds = [MAGIC_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: This PDA is the canonical mint authority for the reward token.
    pub magic_authority: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [game_common::MAGIC_TOKEN_MINT_SEED],
        bump
    )]
    /// Token-2022 mint for MagicToken rewards.
    pub magic_token_mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        token::mint = magic_token_mint,
        token::token_program = token_program
    )]
    /// Token-2022 account receiving newly minted MagicToken rewards.
    pub destination: InterfaceAccount<'info, TokenAccount>,
    #[account(address = anchor_spl::token_interface::spl_token_2022::ID)]
    /// Token-2022 program used for reward minting.
    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<MintRewardViaMarketplace>, amount: u64) -> Result<()> {
    require!(amount > 0, MagicTokenError::InvalidAmount);

    let expected_marketplace_authority =
        derive_foreign_authority(MARKETPLACE_AUTHORITY_SEED, &MARKETPLACE_ID).0;
    require_keys_eq!(
        ctx.accounts.marketplace_authority.key(),
        expected_marketplace_authority,
        MagicTokenError::UnauthorizedCaller
    );

    let signer_seeds: &[&[u8]] = &[MAGIC_AUTHORITY_SEED, &[ctx.bumps.magic_authority]];
    let signer = [signer_seeds];
    let cpi_accounts = MintTo {
        mint: ctx.accounts.magic_token_mint.to_account_info(),
        to: ctx.accounts.destination.to_account_info(),
        authority: ctx.accounts.magic_authority.to_account_info(),
    };
    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        &signer,
    );
    mint_to(cpi_context, amount)
}
