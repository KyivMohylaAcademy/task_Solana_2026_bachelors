use anchor_lang::prelude::*;
use anchor_spl::token::{transfer_checked, Mint, Token, TokenAccount, TransferChecked};
use game_common::{derive_foreign_authority, MARKETPLACE_AUTHORITY_SEED, MARKETPLACE_ID};

use crate::{errors::ItemNftError, state::ItemMetadata};

/// Accounts required for marketplace escrow to release an NFT to a buyer.
#[derive(Accounts)]
pub struct TransferItemViaMarketplace<'info> {
    /// PDA signer controlled by the marketplace program.
    pub marketplace_authority: Signer<'info>,
    /// Recipient wallet that will own the NFT after purchase.
    /// CHECK: The destination ATA owner is validated in the handler.
    pub recipient: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [game_common::ITEM_METADATA_SEED, item_mint.key().as_ref()],
        bump = item_metadata.bump
    )]
    /// Item metadata PDA whose owner field is updated after purchase.
    pub item_metadata: Account<'info, ItemMetadata>,
    /// NFT mint held in marketplace escrow.
    pub item_mint: Account<'info, Mint>,
    #[account(mut)]
    /// Marketplace-controlled token account currently holding the NFT.
    pub source_item_account: Account<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = item_mint
    )]
    /// Buyer ATA that receives the NFT from escrow.
    pub destination_item_account: Account<'info, TokenAccount>,
    /// SPL Token program used for transfer_checked.
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<TransferItemViaMarketplace>) -> Result<()> {
    let expected_marketplace_authority =
        derive_foreign_authority(MARKETPLACE_AUTHORITY_SEED, &MARKETPLACE_ID).0;
    require_keys_eq!(
        ctx.accounts.marketplace_authority.key(),
        expected_marketplace_authority,
        ItemNftError::UnauthorizedCaller
    );
    require_keys_eq!(
        ctx.accounts.item_metadata.mint,
        ctx.accounts.item_mint.key(),
        ItemNftError::InvalidItemMint
    );
    require_keys_eq!(
        ctx.accounts.source_item_account.owner,
        ctx.accounts.marketplace_authority.key(),
        ItemNftError::InvalidItemTokenAccount
    );
    require_keys_eq!(
        ctx.accounts.source_item_account.mint,
        ctx.accounts.item_mint.key(),
        ItemNftError::InvalidItemTokenAccount
    );
    require_keys_eq!(
        ctx.accounts.destination_item_account.owner,
        ctx.accounts.recipient.key(),
        ItemNftError::InvalidRecipientTokenAccount
    );
    require!(
        ctx.accounts.source_item_account.amount == 1,
        ItemNftError::InvalidNftAmount
    );

    let transfer_accounts = TransferChecked {
        from: ctx.accounts.source_item_account.to_account_info(),
        mint: ctx.accounts.item_mint.to_account_info(),
        to: ctx.accounts.destination_item_account.to_account_info(),
        authority: ctx.accounts.marketplace_authority.to_account_info(),
    };
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
    );
    transfer_checked(transfer_ctx, 1, 0)?;

    ctx.accounts.item_metadata.owner = ctx.accounts.recipient.key();
    Ok(())
}
