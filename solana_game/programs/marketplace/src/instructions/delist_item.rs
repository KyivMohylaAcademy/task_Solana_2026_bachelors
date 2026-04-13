use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{transfer, Mint, Token, TokenAccount, Transfer},
};
use game_shared::{GameError, LISTING_SEED};
use crate::state::Listing;

pub fn handler(ctx: Context<DelistItem>) -> Result<()> {
    let nft_mint_key = ctx.accounts.listing.nft_mint;
    let bump         = ctx.accounts.listing.bump_arr();
    let listing_seeds: &[&[u8]] = &[LISTING_SEED, nft_mint_key.as_ref(), &bump];

    transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            Transfer {
                from:      ctx.accounts.escrow_nft_ata.to_account_info(),
                to:        ctx.accounts.seller_nft_ata.to_account_info(),
                authority: ctx.accounts.listing.to_account_info(),
            },
            &[listing_seeds],
        ),
        1,
    )?;

    msg!("Delisted: {}", nft_mint_key);
    Ok(())
}

#[derive(Accounts)]
pub struct DelistItem<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,

    pub nft_mint: Account<'info, Mint>,

    #[account(
        mut,
        close      = seller,
        seeds      = [LISTING_SEED, nft_mint.key().as_ref()],
        bump       = listing.bump,
        constraint = listing.seller == seller.key() @ GameError::NotOwner,
    )]
    pub listing: Account<'info, Listing>,

    #[account(
        mut,
        associated_token::mint      = nft_mint,
        associated_token::authority = listing,
    )]
    pub escrow_nft_ata: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer                       = seller,
        associated_token::mint      = nft_mint,
        associated_token::authority = seller,
    )]
    pub seller_nft_ata: Account<'info, TokenAccount>,

    pub token_program:            Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program:           Program<'info, System>,
}
