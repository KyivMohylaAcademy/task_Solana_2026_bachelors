use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

use crate::errors::MarketplaceError;
use crate::state::*;

/// Локальна копія `GameConfig` для читання зовнішнього акаунта
/// з програми `resource_manager`.
#[allow(dead_code)]
#[derive(AnchorDeserialize, Clone)]
struct ExternalGameConfig {
    pub admin: Pubkey,
    pub resource_mints: [Pubkey; 6],
    pub magic_token_mint: Pubkey,
    pub item_prices: [u64; 4],
    pub bump: u8,
}

/// Локальна копія `ItemMetadata` для читання зовнішнього акаунта
/// з програми `item_nft`.
#[allow(dead_code)]
#[derive(AnchorDeserialize, Clone)]
struct ExternalItemMetadata {
    pub item_type: u8,
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}

/// Зчитує та перевіряє акаунт конфігурації гри з `resource_manager`.
fn load_game_config(account: &AccountInfo<'_>) -> Result<ExternalGameConfig> {
    require_keys_eq!(
        *account.owner,
        resource_manager::ID,
        MarketplaceError::InvalidGameConfig
    );
    let data = account.try_borrow_data()?;
    require!(data.len() >= 8, MarketplaceError::InvalidGameConfig);
    ExternalGameConfig::try_from_slice(&data[8..])
        .map_err(|_| error!(MarketplaceError::InvalidGameConfig))
}

/// Зчитує та перевіряє акаунт метаданих предмета з `item_nft`.
fn load_item_metadata(account: &AccountInfo<'_>) -> Result<ExternalItemMetadata> {
    require_keys_eq!(
        *account.owner,
        item_nft::ID,
        MarketplaceError::InvalidItemMetadata
    );
    let data = account.try_borrow_data()?;
    require!(data.len() >= 8, MarketplaceError::InvalidItemMetadata);
    ExternalItemMetadata::try_from_slice(&data[8..])
        .map_err(|_| error!(MarketplaceError::InvalidItemMetadata))
}

/// Створює лістинг NFT-предмета за ціною з конфігурації гри.
pub fn handler(ctx: Context<ListItem>) -> Result<()> {
    let game_config = load_game_config(&ctx.accounts.game_config.to_account_info())?;
    let item_metadata = load_item_metadata(&ctx.accounts.item_metadata.to_account_info())?;
    let item_type = item_metadata.item_type as usize;
    require!(
        item_type < game_config.item_prices.len(),
        MarketplaceError::InvalidItemType
    );

    let price = game_config.item_prices[item_type];
    require!(price > 0, MarketplaceError::InvalidPrice);

    let listing = &mut ctx.accounts.listing;
    listing.seller = ctx.accounts.seller.key();
    listing.nft_mint = ctx.accounts.nft_mint.key();
    listing.item_type = item_metadata.item_type;
    listing.price = price;
    listing.bump = ctx.bumps.listing;

    token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.seller_nft_account.to_account_info(),
                to: ctx.accounts.escrow_nft_account.to_account_info(),
                authority: ctx.accounts.seller.to_account_info(),
            },
        ),
        1,
    )?;

    Ok(())
}

/// Акаунти інструкції `list_item`.
#[derive(Accounts)]
pub struct ListItem<'info> {
    /// Продавець, який виставляє предмет на продаж.
    #[account(mut)]
    pub seller: Signer<'info>,

    /// CHECK: Акаунт перевіряється в обробнику через owner програми `resource_manager`.
    pub game_config: UncheckedAccount<'info>,
    /// Mint NFT-предмета, який виставляється на продаж.
    pub nft_mint: Account<'info, Mint>,

    /// CHECK: Акаунт перевіряється в обробнику через owner програми `item_nft`.
    #[account(
        seeds = [item_nft::state::ITEM_METADATA_SEED, nft_mint.key().as_ref()],
        bump,
        seeds::program = item_nft::ID,
    )]
    pub item_metadata: UncheckedAccount<'info>,

    /// Токен-акаунт продавця, з якого NFT переводиться в escrow.
    #[account(
        mut,
        constraint = seller_nft_account.mint == nft_mint.key(),
        constraint = seller_nft_account.owner == seller.key(),
        constraint = seller_nft_account.amount == 1,
    )]
    pub seller_nft_account: Account<'info, TokenAccount>,

    /// CHECK: PDA маркетплейсу.
    #[account(
        seeds = [MARKETPLACE_AUTHORITY_SEED],
        bump
    )]
    pub marketplace_authority: UncheckedAccount<'info>,

    /// Escrow-акаунт маркетплейсу для зберігання NFT під час продажу.
    #[account(
        init_if_needed,
        payer = seller,
        associated_token::mint = nft_mint,
        associated_token::authority = marketplace_authority,
    )]
    pub escrow_nft_account: Account<'info, TokenAccount>,

    /// PDA лістингу з продавцем, типом предмета і ціною.
    #[account(
        init,
        payer = seller,
        space = 8 + Listing::INIT_SPACE,
        seeds = [LISTING_SEED, nft_mint.key().as_ref()],
        bump
    )]
    pub listing: Account<'info, Listing>,

    /// Програма SPL Token для переказу NFT в escrow.
    pub token_program: Program<'info, Token>,
    /// Програма ATA для створення escrow-акаунта.
    pub associated_token_program: Program<'info, AssociatedToken>,
    /// Системна програма для створення PDA лістингу.
    pub system_program: Program<'info, System>,
}
