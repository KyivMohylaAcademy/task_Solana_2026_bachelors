use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{transfer, Mint, Token, TokenAccount, Transfer},
};
use game_shared::{GameError, ITEM_METADATA_SEED, LISTING_SEED};
use item_nft::ItemMetadata;
use crate::state::Listing;

pub fn handler(ctx: Context<ListItem>) -> Result<()> {
    let listing = &mut ctx.accounts.listing;
    listing.seller    = ctx.accounts.seller.key();
    listing.nft_mint  = ctx.accounts.nft_mint.key();
    listing.item_type = ctx.accounts.item_metadata.item_type;
    listing.bump      = ctx.bumps.listing;

    transfer(
        CpiContext::new(
            ctx.accounts.token_program.key(),
            Transfer {
                from:      ctx.accounts.seller_nft_ata.to_account_info(),
                to:        ctx.accounts.escrow_nft_ata.to_account_info(),
                authority: ctx.accounts.seller.to_account_info(),
            },
        ),
        1,
    )?;

    msg!("Item listed: {}", ctx.accounts.nft_mint.key());
    Ok(())
}

#[derive(Accounts)]
pub struct ListItem<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,

    pub nft_mint: Account<'info, Mint>,

    #[account(
        seeds          = [ITEM_METADATA_SEED, nft_mint.key().as_ref()],
        bump           = item_metadata.bump,
        seeds::program = item_nft::ID,
        constraint     = item_metadata.owner == seller.key() @ GameError::NotOwner,
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    #[account(
        init,
        payer = seller,
        space = 8 + Listing::INIT_SPACE,
        seeds = [LISTING_SEED, nft_mint.key().as_ref()],
        bump,
    )]
    pub listing: Account<'info, Listing>,

    #[account(
        mut,
        associated_token::mint      = nft_mint,
        associated_token::authority = seller,
    )]
    pub seller_nft_ata: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer                       = seller,
        associated_token::mint      = nft_mint,
        associated_token::authority = listing,
    )]
    pub escrow_nft_ata: Account<'info, TokenAccount>,

    pub token_program:            Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program:           Program<'info, System>,
}
