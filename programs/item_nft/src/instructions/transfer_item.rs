use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::{
        create_idempotent, get_associated_token_address_with_program_id, AssociatedToken, Create,
    },
    token::{transfer_checked, Mint, Token, TokenAccount, TransferChecked},
};

use crate::{errors::ItemNftError, state::ItemMetadata};

/// Accounts required for a standard NFT transfer between two players.
#[derive(Accounts)]
pub struct TransferItem<'info> {
    /// Current NFT owner authorizing the transfer.
    #[account(mut)]
    pub owner: Signer<'info>,
    /// Recipient wallet that will receive ownership of the NFT.
    /// CHECK: The ATA address is derived and validated in the handler.
    pub recipient: UncheckedAccount<'info>,
    #[account(
        mut,
        seeds = [game_common::ITEM_METADATA_SEED, item_mint.key().as_ref()],
        bump = item_metadata.bump
    )]
    /// Item metadata PDA whose owner field is updated after transfer.
    pub item_metadata: Account<'info, ItemMetadata>,
    /// NFT mint being transferred.
    pub item_mint: Account<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = item_mint,
        associated_token::authority = owner
    )]
    /// Sender ATA currently holding the NFT.
    pub owner_item_account: Account<'info, TokenAccount>,
    /// CHECK: ATA address is validated and created idempotently if needed.
    #[account(mut)]
    pub recipient_item_account: UncheckedAccount<'info>,
    /// SPL Token program used for transfer_checked.
    pub token_program: Program<'info, Token>,
    /// Associated Token Program used to create the recipient ATA.
    pub associated_token_program: Program<'info, AssociatedToken>,
    /// System program used by the ATA creation CPI.
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<TransferItem>) -> Result<()> {
    require_keys_eq!(
        ctx.accounts.item_metadata.owner,
        ctx.accounts.owner.key(),
        ItemNftError::InvalidItemOwner
    );
    require_keys_eq!(
        ctx.accounts.item_metadata.mint,
        ctx.accounts.item_mint.key(),
        ItemNftError::InvalidItemMint
    );
    require!(
        ctx.accounts.owner_item_account.amount == 1,
        ItemNftError::InvalidNftAmount
    );

    let expected_recipient_ata = get_associated_token_address_with_program_id(
        &ctx.accounts.recipient.key(),
        &ctx.accounts.item_mint.key(),
        &anchor_spl::token::ID,
    );
    require_keys_eq!(
        ctx.accounts.recipient_item_account.key(),
        expected_recipient_ata,
        ItemNftError::InvalidRecipientTokenAccount
    );

    let create_accounts = Create {
        payer: ctx.accounts.owner.to_account_info(),
        associated_token: ctx.accounts.recipient_item_account.to_account_info(),
        authority: ctx.accounts.recipient.to_account_info(),
        mint: ctx.accounts.item_mint.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
    };
    let create_ctx = CpiContext::new(
        ctx.accounts.associated_token_program.to_account_info(),
        create_accounts,
    );
    create_idempotent(create_ctx)?;

    let transfer_accounts = TransferChecked {
        from: ctx.accounts.owner_item_account.to_account_info(),
        mint: ctx.accounts.item_mint.to_account_info(),
        to: ctx.accounts.recipient_item_account.to_account_info(),
        authority: ctx.accounts.owner.to_account_info(),
    };
    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
    );
    transfer_checked(transfer_ctx, 1, 0)?;

    ctx.accounts.item_metadata.owner = ctx.accounts.recipient.key();
    Ok(())
}
