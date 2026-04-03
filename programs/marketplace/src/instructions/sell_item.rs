use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::{
        create_idempotent, get_associated_token_address_with_program_id, AssociatedToken, Create,
    },
    token::{Mint, Token, TokenAccount},
    token_interface::{Mint as InterfaceMint, TokenInterface},
};
use game_common::MARKETPLACE_AUTHORITY_SEED;
use item_nft::program::ItemNft;
use item_nft::{self, cpi::accounts::BurnItemViaMarketplace as BurnItemViaMarketplaceAccounts};
use magic_token::program::MagicToken;
use magic_token::{self, cpi::accounts::MintRewardViaMarketplace as MintRewardViaMarketplaceAccounts};

use crate::errors::MarketplaceError;

/// Accounts required to sell an NFT directly to the marketplace for freshly minted MagicToken.
#[derive(Accounts)]
pub struct SellItem<'info> {
    /// Seller liquidating the NFT and funding ATA creation if needed.
    #[account(mut)]
    pub user: Signer<'info>,
    /// Shared game config that exposes the reward mint and item prices.
    pub game_config: Account<'info, resource_manager::state::GameConfig>,
    #[account(mut)]
    /// Item metadata PDA used to resolve item type and ownership.
    pub item_metadata: Account<'info, item_nft::state::ItemMetadata>,
    #[account(mut)]
    /// NFT mint being burned during the sale.
    pub item_mint: Account<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = item_mint,
        associated_token::authority = user
    )]
    /// Seller ATA currently holding the NFT.
    pub user_item_account: Account<'info, TokenAccount>,
    #[account(
        seeds = [MARKETPLACE_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: This must be the marketplace PDA signer used for downstream CPI authorization.
    pub marketplace_authority: UncheckedAccount<'info>,
    /// CPI handle for the item NFT program.
    pub item_nft_program: Program<'info, ItemNft>,
    /// CPI handle for the MagicToken program.
    pub magic_token_program: Program<'info, MagicToken>,
    /// CHECK: This PDA is revalidated by the magic_token program before minting rewards.
    pub magic_authority: UncheckedAccount<'info>,
    #[account(mut)]
    /// Token-2022 MagicToken mint receiving new supply during the sale.
    pub magic_token_mint: InterfaceAccount<'info, InterfaceMint>,
    /// CHECK: ATA address is validated and created idempotently if needed.
    #[account(mut)]
    pub user_reward_account: UncheckedAccount<'info>,
    /// SPL Token program used for NFT burn operations.
    pub nft_token_program: Program<'info, Token>,
    #[account(address = anchor_spl::token_interface::spl_token_2022::ID)]
    /// Token-2022 program used for MagicToken minting.
    pub reward_token_program: Interface<'info, TokenInterface>,
    /// Associated Token Program used for reward ATA creation.
    pub associated_token_program: Program<'info, AssociatedToken>,
    /// System program used by ATA creation CPI.
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<SellItem>) -> Result<()> {
    require_keys_eq!(
        ctx.accounts.magic_token_mint.key(),
        ctx.accounts.game_config.magic_token_mint,
        MarketplaceError::InvalidMagicTokenMint
    );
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
    let reward_amount = ctx.accounts.game_config.item_prices[item_type_index];

    let expected_reward_account = get_associated_token_address_with_program_id(
        &ctx.accounts.user.key(),
        &ctx.accounts.magic_token_mint.key(),
        &anchor_spl::token_interface::spl_token_2022::ID,
    );
    require_keys_eq!(
        ctx.accounts.user_reward_account.key(),
        expected_reward_account,
        MarketplaceError::InvalidSellerRewardAccount
    );

    let create_reward_accounts = Create {
        payer: ctx.accounts.user.to_account_info(),
        associated_token: ctx.accounts.user_reward_account.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
        mint: ctx.accounts.magic_token_mint.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        token_program: ctx.accounts.reward_token_program.to_account_info(),
    };
    let create_reward_ctx = CpiContext::new(
        ctx.accounts.associated_token_program.to_account_info(),
        create_reward_accounts,
    );
    create_idempotent(create_reward_ctx)?;

    let (_, marketplace_bump) =
        Pubkey::find_program_address(&[MARKETPLACE_AUTHORITY_SEED], &crate::ID);
    let signer_seeds: &[&[u8]] = &[MARKETPLACE_AUTHORITY_SEED, &[marketplace_bump]];
    let signer = [signer_seeds];

    let burn_accounts = BurnItemViaMarketplaceAccounts {
        user: ctx.accounts.user.to_account_info(),
        marketplace_authority: ctx.accounts.marketplace_authority.to_account_info(),
        item_metadata: ctx.accounts.item_metadata.to_account_info(),
        item_mint: ctx.accounts.item_mint.to_account_info(),
        user_item_account: ctx.accounts.user_item_account.to_account_info(),
        token_program: ctx.accounts.nft_token_program.to_account_info(),
    };
    let burn_ctx = CpiContext::new_with_signer(
        ctx.accounts.item_nft_program.to_account_info(),
        burn_accounts,
        &signer,
    );
    item_nft::cpi::burn_item_via_marketplace(burn_ctx)?;

    let reward_accounts = MintRewardViaMarketplaceAccounts {
        marketplace_authority: ctx.accounts.marketplace_authority.to_account_info(),
        magic_authority: ctx.accounts.magic_authority.to_account_info(),
        magic_token_mint: ctx.accounts.magic_token_mint.to_account_info(),
        destination: ctx.accounts.user_reward_account.to_account_info(),
        token_program: ctx.accounts.reward_token_program.to_account_info(),
    };
    let reward_ctx = CpiContext::new_with_signer(
        ctx.accounts.magic_token_program.to_account_info(),
        reward_accounts,
        &signer,
    );
    magic_token::cpi::mint_reward_via_marketplace(reward_ctx, reward_amount)
}
