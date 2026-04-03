use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::{
        create_idempotent, get_associated_token_address_with_program_id, AssociatedToken, Create,
    },
    token::{transfer_checked, Mint, Token, TokenAccount, TransferChecked},
};
use game_common::{LISTING_SEED, MARKETPLACE_AUTHORITY_SEED};

use crate::{errors::MarketplaceError, state::Listing};

/// Accounts required to escrow an NFT in a marketplace listing.
#[derive(Accounts)]
pub struct ListItem<'info> {
    /// Seller listing the NFT and funding listing/vault creation.
    #[account(mut)]
    pub user: Signer<'info>,
    /// Shared game config that exposes canonical item prices.
    pub game_config: Account<'info, resource_manager::state::GameConfig>,
    #[account(
        mut,
        seeds = [game_common::ITEM_METADATA_SEED, item_mint.key().as_ref()],
        seeds::program = item_nft::ID,
        bump = item_metadata.bump
    )]
    /// Item metadata PDA used to validate current ownership and item type.
    pub item_metadata: Account<'info, item_nft::state::ItemMetadata>,
    /// NFT mint being placed into marketplace escrow.
    pub item_mint: Account<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = item_mint,
        associated_token::authority = user
    )]
    /// Seller ATA currently holding the NFT.
    pub user_item_account: Account<'info, TokenAccount>,
    #[account(
        init,
        payer = user,
        seeds = [LISTING_SEED, item_mint.key().as_ref()],
        bump,
        space = 8 + Listing::INIT_SPACE
    )]
    /// Listing PDA created for this item mint.
    pub listing: Account<'info, Listing>,
    #[account(
        seeds = [MARKETPLACE_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: This PDA is the escrow authority for listed NFTs.
    pub marketplace_authority: UncheckedAccount<'info>,
    /// CHECK: ATA address is validated and created idempotently if needed.
    #[account(mut)]
    pub vault_item_account: UncheckedAccount<'info>,
    /// SPL Token program used for NFT escrow transfers.
    pub token_program: Program<'info, Token>,
    /// Associated Token Program used to create escrow ATAs.
    pub associated_token_program: Program<'info, AssociatedToken>,
    /// System program used by ATA creation CPI and listing allocation.
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<ListItem>) -> Result<()> {
    require_keys_eq!(
        ctx.accounts.item_metadata.owner,
        ctx.accounts.user.key(),
        MarketplaceError::InvalidItemOwner
    );
    require_keys_eq!(
        ctx.accounts.item_metadata.mint,
        ctx.accounts.item_mint.key(),
        MarketplaceError::InvalidItemMint
    );

    let item_type_index = ctx.accounts.item_metadata.item_type as usize;
    require!(
        item_type_index < game_common::ITEM_COUNT,
        MarketplaceError::InvalidItemType
    );
    require!(
        ctx.accounts.user_item_account.amount == 1,
        MarketplaceError::InvalidNftAmount
    );

    let expected_vault = get_associated_token_address_with_program_id(
        &ctx.accounts.marketplace_authority.key(),
        &ctx.accounts.item_mint.key(),
        &anchor_spl::token::ID,
    );
    require_keys_eq!(
        ctx.accounts.vault_item_account.key(),
        expected_vault,
        MarketplaceError::InvalidVaultAccount
    );

    let create_vault_accounts = Create {
        payer: ctx.accounts.user.to_account_info(),
        associated_token: ctx.accounts.vault_item_account.to_account_info(),
        authority: ctx.accounts.marketplace_authority.to_account_info(),
        mint: ctx.accounts.item_mint.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
    };
    let create_vault_ctx = CpiContext::new(
        ctx.accounts.associated_token_program.to_account_info(),
        create_vault_accounts,
    );
    create_idempotent(create_vault_ctx)?;

    let transfer_accounts = TransferChecked {
        from: ctx.accounts.user_item_account.to_account_info(),
        mint: ctx.accounts.item_mint.to_account_info(),
        to: ctx.accounts.vault_item_account.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
    );
    transfer_checked(transfer_ctx, 1, 0)?;

    ctx.accounts.listing.seller = ctx.accounts.user.key();
    ctx.accounts.listing.item_mint = ctx.accounts.item_mint.key();
    ctx.accounts.listing.item_type = ctx.accounts.item_metadata.item_type;
    ctx.accounts.listing.price = ctx.accounts.game_config.item_prices[item_type_index];
    ctx.accounts.listing.bump = ctx.bumps.listing;

    Ok(())
}
