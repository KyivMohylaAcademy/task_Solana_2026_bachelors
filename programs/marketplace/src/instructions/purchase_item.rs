use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::{
        create_idempotent, get_associated_token_address_with_program_id, AssociatedToken, Create,
    },
    token::{Mint, Token, TokenAccount},
    token_interface::{
        transfer_checked, Mint as InterfaceMint, TokenAccount as InterfaceTokenAccount,
        TokenInterface, TransferChecked,
    },
};
use game_common::{LISTING_SEED, MARKETPLACE_AUTHORITY_SEED};
use item_nft::program::ItemNft;
use item_nft::{self, cpi::accounts::TransferItemViaMarketplace as TransferItemViaMarketplaceAccounts};

use crate::{errors::MarketplaceError, state::Listing};

/// Accounts required to buy a listed NFT from another player using MagicToken.
#[derive(Accounts)]
pub struct PurchaseItem<'info> {
    /// Buyer paying MagicToken and receiving the NFT.
    #[account(mut)]
    pub buyer: Signer<'info>,
    /// Seller that will receive MagicToken payment and reclaimed listing rent.
    /// CHECK: Listing contents are validated against this key in the handler.
    #[account(mut)]
    pub seller: UncheckedAccount<'info>,
    /// Shared game config that exposes the canonical MagicToken mint.
    pub game_config: Account<'info, resource_manager::state::GameConfig>,
    #[account(
        mut,
        close = seller,
        seeds = [LISTING_SEED, item_mint.key().as_ref()],
        bump = listing.bump
    )]
    /// Listing PDA describing the NFT escrow and fixed MagicToken price.
    pub listing: Account<'info, Listing>,
    #[account(
        mut,
        seeds = [game_common::ITEM_METADATA_SEED, item_mint.key().as_ref()],
        seeds::program = item_nft::ID,
        bump = item_metadata.bump
    )]
    /// Item metadata PDA that will be updated to the buyer after purchase.
    pub item_metadata: Account<'info, item_nft::state::ItemMetadata>,
    /// NFT mint held in marketplace escrow.
    pub item_mint: Account<'info, Mint>,
    #[account(mut)]
    /// Marketplace escrow ATA currently holding the NFT.
    pub vault_item_account: Account<'info, TokenAccount>,
    /// CHECK: ATA address is validated and created idempotently if needed.
    #[account(mut)]
    pub buyer_item_account: UncheckedAccount<'info>,
    #[account(
        seeds = [MARKETPLACE_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: This PDA is the escrow authority for listed NFTs.
    pub marketplace_authority: UncheckedAccount<'info>,
    /// CPI handle for the item NFT program.
    pub item_nft_program: Program<'info, ItemNft>,
    #[account(mut)]
    /// Token-2022 MagicToken mint used for payment.
    pub magic_token_mint: InterfaceAccount<'info, InterfaceMint>,
    #[account(mut)]
    /// Buyer's Token-2022 MagicToken account used to pay for the NFT.
    pub buyer_reward_account: InterfaceAccount<'info, InterfaceTokenAccount>,
    /// CHECK: ATA address is validated and created idempotently if needed.
    #[account(mut)]
    pub seller_reward_account: UncheckedAccount<'info>,
    /// SPL Token program used for NFT escrow transfers.
    pub nft_token_program: Program<'info, Token>,
    #[account(address = anchor_spl::token_interface::spl_token_2022::ID)]
    /// Token-2022 program used for MagicToken payment transfer.
    pub reward_token_program: Interface<'info, TokenInterface>,
    /// Associated Token Program used to create ATAs for buyer/seller.
    pub associated_token_program: Program<'info, AssociatedToken>,
    /// System program used by ATA creation CPI.
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<PurchaseItem>) -> Result<()> {
    require_keys_eq!(
        ctx.accounts.magic_token_mint.key(),
        ctx.accounts.game_config.magic_token_mint,
        MarketplaceError::InvalidMagicTokenMint
    );
    require_keys_eq!(
        ctx.accounts.listing.seller,
        ctx.accounts.seller.key(),
        MarketplaceError::InvalidListingSeller
    );
    require_keys_eq!(
        ctx.accounts.listing.item_mint,
        ctx.accounts.item_mint.key(),
        MarketplaceError::InvalidItemMint
    );
    require_keys_eq!(
        ctx.accounts.item_metadata.mint,
        ctx.accounts.item_mint.key(),
        MarketplaceError::InvalidItemMint
    );
    require_keys_eq!(
        ctx.accounts.item_metadata.owner,
        ctx.accounts.seller.key(),
        MarketplaceError::InvalidItemOwner
    );
    require_keys_eq!(
        ctx.accounts.buyer_reward_account.owner,
        ctx.accounts.buyer.key(),
        MarketplaceError::InvalidBuyerRewardAccount
    );
    require_keys_eq!(
        ctx.accounts.buyer_reward_account.mint,
        ctx.accounts.magic_token_mint.key(),
        MarketplaceError::InvalidMagicTokenMint
    );
    require!(
        ctx.accounts.buyer_reward_account.amount >= ctx.accounts.listing.price,
        MarketplaceError::InsufficientMagicTokenBalance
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
    require!(
        ctx.accounts.vault_item_account.amount == 1,
        MarketplaceError::InvalidNftAmount
    );

    let expected_buyer_item_account = get_associated_token_address_with_program_id(
        &ctx.accounts.buyer.key(),
        &ctx.accounts.item_mint.key(),
        &anchor_spl::token::ID,
    );
    require_keys_eq!(
        ctx.accounts.buyer_item_account.key(),
        expected_buyer_item_account,
        MarketplaceError::InvalidBuyerItemAccount
    );

    let expected_seller_reward_account = get_associated_token_address_with_program_id(
        &ctx.accounts.seller.key(),
        &ctx.accounts.magic_token_mint.key(),
        &anchor_spl::token_interface::spl_token_2022::ID,
    );
    require_keys_eq!(
        ctx.accounts.seller_reward_account.key(),
        expected_seller_reward_account,
        MarketplaceError::InvalidSellerRewardAccount
    );

    let create_buyer_item_accounts = Create {
        payer: ctx.accounts.buyer.to_account_info(),
        associated_token: ctx.accounts.buyer_item_account.to_account_info(),
        authority: ctx.accounts.buyer.to_account_info(),
        mint: ctx.accounts.item_mint.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        token_program: ctx.accounts.nft_token_program.to_account_info(),
    };
    let create_buyer_item_ctx = CpiContext::new(
        ctx.accounts.associated_token_program.to_account_info(),
        create_buyer_item_accounts,
    );
    create_idempotent(create_buyer_item_ctx)?;

    let create_seller_reward_accounts = Create {
        payer: ctx.accounts.buyer.to_account_info(),
        associated_token: ctx.accounts.seller_reward_account.to_account_info(),
        authority: ctx.accounts.seller.to_account_info(),
        mint: ctx.accounts.magic_token_mint.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        token_program: ctx.accounts.reward_token_program.to_account_info(),
    };
    let create_seller_reward_ctx = CpiContext::new(
        ctx.accounts.associated_token_program.to_account_info(),
        create_seller_reward_accounts,
    );
    create_idempotent(create_seller_reward_ctx)?;

    let payment_accounts = TransferChecked {
        from: ctx.accounts.buyer_reward_account.to_account_info(),
        mint: ctx.accounts.magic_token_mint.to_account_info(),
        to: ctx.accounts.seller_reward_account.to_account_info(),
        authority: ctx.accounts.buyer.to_account_info(),
    };
    let payment_ctx = CpiContext::new(
        ctx.accounts.reward_token_program.to_account_info(),
        payment_accounts,
    );
    transfer_checked(payment_ctx, ctx.accounts.listing.price, 0)?;

    let (_, marketplace_bump) =
        Pubkey::find_program_address(&[MARKETPLACE_AUTHORITY_SEED], &crate::ID);
    let signer_seeds: &[&[u8]] = &[MARKETPLACE_AUTHORITY_SEED, &[marketplace_bump]];
    let signer = [signer_seeds];

    let transfer_accounts = TransferItemViaMarketplaceAccounts {
        marketplace_authority: ctx.accounts.marketplace_authority.to_account_info(),
        recipient: ctx.accounts.buyer.to_account_info(),
        item_metadata: ctx.accounts.item_metadata.to_account_info(),
        item_mint: ctx.accounts.item_mint.to_account_info(),
        source_item_account: ctx.accounts.vault_item_account.to_account_info(),
        destination_item_account: ctx.accounts.buyer_item_account.to_account_info(),
        token_program: ctx.accounts.nft_token_program.to_account_info(),
    };
    let transfer_ctx = CpiContext::new_with_signer(
        ctx.accounts.item_nft_program.to_account_info(),
        transfer_accounts,
        &signer,
    );
    item_nft::cpi::transfer_item_via_marketplace(transfer_ctx)?;

    Ok(())
}
