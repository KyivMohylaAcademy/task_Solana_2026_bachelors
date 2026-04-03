use anchor_lang::prelude::*;
use anchor_spl::token::{burn, close_account, Burn, CloseAccount, Mint, Token, TokenAccount};
use game_common::{derive_foreign_authority, MARKETPLACE_AUTHORITY_SEED, MARKETPLACE_ID};

use crate::{errors::ItemNftError, state::ItemMetadata};

/// Accounts required for `marketplace` to burn an NFT during direct sale-to-market flow.
#[derive(Accounts)]
pub struct BurnItemViaMarketplace<'info> {
    /// Seller that owns the NFT being liquidated.
    #[account(mut)]
    pub user: Signer<'info>,
    /// PDA signer controlled by the marketplace program.
    pub marketplace_authority: Signer<'info>,
    #[account(
        mut,
        close = user,
        seeds = [game_common::ITEM_METADATA_SEED, item_mint.key().as_ref()],
        bump = item_metadata.bump
    )]
    /// Item metadata PDA that will be closed after a successful burn.
    pub item_metadata: Account<'info, ItemMetadata>,
    /// NFT mint being burned.
    #[account(mut)]
    pub item_mint: Account<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = item_mint,
        associated_token::authority = user
    )]
    /// Seller's ATA holding the NFT.
    pub user_item_account: Account<'info, TokenAccount>,
    /// SPL Token program used for NFT burn and ATA close operations.
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<BurnItemViaMarketplace>) -> Result<()> {
    let expected_marketplace_authority =
        derive_foreign_authority(MARKETPLACE_AUTHORITY_SEED, &MARKETPLACE_ID).0;

    require_keys_eq!(
        ctx.accounts.marketplace_authority.key(),
        expected_marketplace_authority,
        ItemNftError::UnauthorizedCaller
    );
    require_keys_eq!(
        ctx.accounts.item_metadata.owner,
        ctx.accounts.user.key(),
        ItemNftError::InvalidItemOwner
    );
    require_keys_eq!(
        ctx.accounts.item_metadata.mint,
        ctx.accounts.item_mint.key(),
        ItemNftError::InvalidItemMint
    );
    require!(
        ctx.accounts.user_item_account.amount == 1,
        ItemNftError::InvalidNftAmount
    );

    let burn_accounts = Burn {
        mint: ctx.accounts.item_mint.to_account_info(),
        from: ctx.accounts.user_item_account.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    burn(
        CpiContext::new(ctx.accounts.token_program.to_account_info(), burn_accounts),
        1,
    )?;

    let close_accounts = CloseAccount {
        account: ctx.accounts.user_item_account.to_account_info(),
        destination: ctx.accounts.user.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    close_account(CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        close_accounts,
    ))?;

    Ok(())
}
