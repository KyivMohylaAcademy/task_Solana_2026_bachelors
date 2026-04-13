use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{close_account, transfer, CloseAccount, Mint, Token, TokenAccount, Transfer},
    token_2022::Token2022,
    token_interface::{Mint as Mint2022, TokenAccount as TokenAccount2022},
};
use game_shared::{CPI_AUTHORITY_SEED, GAME_CONFIG_SEED, ITEM_METADATA_SEED, LISTING_SEED, GameError};
use item_nft::cpi::accounts::UpdateItemOwner;
use item_nft::cpi::update_item_owner;
use item_nft::ItemMetadata;
use magic_token::cpi::accounts::MintMagicToken;
use magic_token::cpi::mint_magic_token;
use resource_manager::GameConfig;
use crate::state::Listing;

pub fn handler(ctx: Context<BuyItem>) -> Result<()> {
    let item_type = ctx.accounts.listing.item_type;
    let price = ctx.accounts.game_config.item_prices[item_type as usize];
    let nft_mint_key = ctx.accounts.listing.nft_mint;
    let bump = ctx.accounts.listing.bump_arr();
    let listing_seeds: &[&[u8]] = &[LISTING_SEED, nft_mint_key.as_ref(), &bump];

    transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            Transfer {
                from:      ctx.accounts.escrow_nft_ata.to_account_info(),
                to:        ctx.accounts.buyer_nft_ata.to_account_info(),
                authority: ctx.accounts.listing.to_account_info(),
            },
            &[listing_seeds],
        ),
        1,
    )?;

    close_account(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            CloseAccount {
                account:     ctx.accounts.escrow_nft_ata.to_account_info(),
                destination: ctx.accounts.seller.to_account_info(),
                authority:   ctx.accounts.listing.to_account_info(),
            },
            &[listing_seeds],
        ),
    )?;

    let cpi_bump = ctx.bumps.cpi_authority;
    let cpi_seeds: &[&[u8]] = &[CPI_AUTHORITY_SEED, &[cpi_bump]];
    mint_magic_token(
        CpiContext::new_with_signer(
            ctx.accounts.magic_token_program.key(),
            MintMagicToken {
                caller_authority: ctx.accounts.cpi_authority.to_account_info(),
                game_config:      ctx.accounts.game_config.to_account_info(),
                mint_authority:   ctx.accounts.magic_mint_authority.to_account_info(),
                mint:             ctx.accounts.magic_token_mint.to_account_info(),
                recipient_ata:    ctx.accounts.seller_magic_ata.to_account_info(),
                token_program:    ctx.accounts.token_program_2022.to_account_info(),
            },
            &[cpi_seeds],
        ),
        price,
    )?;

    update_item_owner(
        CpiContext::new_with_signer(
            ctx.accounts.item_nft_program.key(),
            UpdateItemOwner {
                caller_authority: ctx.accounts.cpi_authority.to_account_info(),
                game_config:      ctx.accounts.game_config.to_account_info(),
                mint:             ctx.accounts.nft_mint.to_account_info(),
                item_metadata:    ctx.accounts.item_metadata.to_account_info(),
            },
            &[cpi_seeds],
        ),
        ctx.accounts.buyer.key(),
    )?;
    msg!("Sold: {} MagicToken minted to seller", price);

    Ok(())
}

#[derive(Accounts)]
pub struct BuyItem<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,

    /// CHECK: Seller wallet; identity is enforced by the listing.seller constraint below.
    #[account(mut)]
    pub seller: UncheckedAccount<'info>,

    #[account(
        mut,
        close      = seller,
        seeds      = [LISTING_SEED, listing.nft_mint.as_ref()],
        bump       = listing.bump,
        constraint = listing.seller == seller.key() @ GameError::NotOwner,
    )]
    pub listing: Box<Account<'info, Listing>>,

    pub nft_mint: Account<'info, Mint>,

    #[account(
        seeds          = [GAME_CONFIG_SEED],
        bump           = game_config.bump,
        seeds::program = resource_manager::ID,
    )]
    pub game_config: Box<Account<'info, GameConfig>>,

    #[account(seeds = [CPI_AUTHORITY_SEED], bump)]
    pub cpi_authority: SystemAccount<'info>,

    #[account(
        mut,
        associated_token::mint      = nft_mint,
        associated_token::authority = listing,
    )]
    pub escrow_nft_ata: Box<Account<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer                       = buyer,
        associated_token::mint      = nft_mint,
        associated_token::authority = buyer,
    )]
    pub buyer_nft_ata: Box<Account<'info, TokenAccount>>,

    #[account(
        init_if_needed,
        payer                           = buyer,
        associated_token::mint          = magic_token_mint,
        associated_token::authority     = seller,
        associated_token::token_program = token_program_2022,
    )]
    pub seller_magic_ata: Box<InterfaceAccount<'info, TokenAccount2022>>,

    /// CHECK: PDA mint authority for MagicToken; its address is validated inside the magic_token CPI.
    pub magic_mint_authority: UncheckedAccount<'info>,

    #[account(mut)]
    pub magic_token_mint: InterfaceAccount<'info, Mint2022>,

    #[account(
        mut,
        seeds          = [ITEM_METADATA_SEED, nft_mint.key().as_ref()],
        bump           = item_metadata.bump,
        seeds::program = item_nft::ID,
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    pub item_nft_program:         Program<'info, item_nft::program::ItemNft>,
    pub magic_token_program:      Program<'info, magic_token::program::MagicToken>,
    pub token_program:            Program<'info, Token>,
    pub token_program_2022:       Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program:           Program<'info, System>,
}
