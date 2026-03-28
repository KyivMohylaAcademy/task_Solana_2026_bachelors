use anchor_lang::prelude::*;
use anchor_spl::token::{self, CloseAccount, Mint, Token, TokenAccount, Transfer};

use crate::errors::MarketplaceError;
use crate::state::*;

/// Скасовує лістинг і повертає NFT на токен-акаунт продавця.
pub fn handler(ctx: Context<DelistItem>) -> Result<()> {
    let signer_seeds: &[&[u8]] = &[
        MARKETPLACE_AUTHORITY_SEED,
        &[ctx.bumps.marketplace_authority],
    ];

    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.escrow_nft_account.to_account_info(),
                to: ctx.accounts.seller_nft_account.to_account_info(),
                authority: ctx.accounts.marketplace_authority.to_account_info(),
            },
            &[signer_seeds],
        ),
        1,
    )?;

    token::close_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        CloseAccount {
            account: ctx.accounts.escrow_nft_account.to_account_info(),
            destination: ctx.accounts.seller.to_account_info(),
            authority: ctx.accounts.marketplace_authority.to_account_info(),
        },
        &[signer_seeds],
    ))?;

    Ok(())
}

/// Акаунти інструкції `delist_item`.
#[derive(Accounts)]
pub struct DelistItem<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,

    pub nft_mint: Account<'info, Mint>,

    #[account(
        mut,
        close = seller,
        seeds = [LISTING_SEED, nft_mint.key().as_ref()],
        bump = listing.bump,
        has_one = seller @ MarketplaceError::NotSeller,
        constraint = listing.nft_mint == nft_mint.key()
    )]
    pub listing: Account<'info, Listing>,

    /// CHECK: PDA authority маркетплейсу.
    #[account(
        seeds = [MARKETPLACE_AUTHORITY_SEED],
        bump
    )]
    pub marketplace_authority: UncheckedAccount<'info>,

    #[account(
        mut,
        constraint = escrow_nft_account.mint == nft_mint.key(),
        constraint = escrow_nft_account.owner == marketplace_authority.key(),
        constraint = escrow_nft_account.amount == 1,
    )]
    pub escrow_nft_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = seller_nft_account.mint == nft_mint.key(),
        constraint = seller_nft_account.owner == seller.key(),
    )]
    pub seller_nft_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}
