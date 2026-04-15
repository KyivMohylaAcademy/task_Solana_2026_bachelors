use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

use crate::constants::AUTHORITY_SEED;
use crate::errors::ItemError;
use crate::state::ItemMetadata;

/// Transfers an item NFT from the current owner to a new owner.
/// Handles the full Thaw -> TransferChecked -> Freeze lifecycle
/// to safely move a frozen NFT between associated token accounts.
pub fn handler(ctx: Context<TransferItem>, new_owner: Pubkey) -> Result<()> {
    let metadata = &ctx.accounts.item_metadata;

    // --- Authorization & State Validation ---

    // Signer must match the recorded owner in item metadata
    require_keys_eq!(
        metadata.owner,
        ctx.accounts.current_owner.key(),
        ItemError::OwnerMismatch
    );

    // Mint in context must match the recorded mint in item metadata
    require_keys_eq!(
        metadata.mint,
        ctx.accounts.mint.key(),
        ItemError::MintMismatch
    );

    // Prevent sending item back to the same owner
    require!(
        new_owner != ctx.accounts.current_owner.key(),
        ItemError::CircularTransfer
    );

    // --- Signer Seeds ---
    let auth_bump = ctx.bumps.item_authority;
    let signer_seeds: &[&[&[u8]]] = &[&[AUTHORITY_SEED, &[auth_bump]]];

    // --- Step 1: Thaw the current owner's ATA ---
    // Required because NFTs are kept frozen between transfers
    token::thaw_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        token::ThawAccount {
            account: ctx.accounts.current_ata.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            authority: ctx.accounts.item_authority.to_account_info(),
        },
        signer_seeds,
    ))?;

    // --- Step 2: Transfer the token to the new owner's ATA ---
    // Uses transfer_checked to verify mint decimals (0 for NFT)
    token::transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            token::TransferChecked {
                from: ctx.accounts.current_ata.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.new_ata.to_account_info(),
                authority: ctx.accounts.current_owner.to_account_info(),
            },
        ),
        1,
        0, // decimals = 0 for NFT
    )?;

    // --- Step 3: Freeze the new owner's ATA ---
    // Re-lock the token so it cannot be moved without program authority
    token::freeze_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        token::FreezeAccount {
            account: ctx.accounts.new_ata.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            authority: ctx.accounts.item_authority.to_account_info(),
        },
        signer_seeds,
    ))?;

    // --- Update On-Chain State ---
    let metadata_update = &mut ctx.accounts.item_metadata;
    metadata_update.owner = new_owner;
    metadata_update.ata = ctx.accounts.new_ata.key();

    Ok(())
}

#[derive(Accounts)]
pub struct TransferItem<'info> {
    /// The item's on-chain metadata PDA — updated with new owner and ATA
    #[account(mut)]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// Current owner must sign to authorize the transfer
    #[account(mut)]
    pub current_owner: Signer<'info>,

    /// CHECK: New owner pubkey — used only for new ATA derivation
    pub new_owner: UncheckedAccount<'info>,

    /// The NFT mint — used for ATA constraint derivation and CPI calls
    pub mint: Account<'info, Mint>,

    /// Current owner's ATA — must hold the NFT being transferred
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = current_owner
    )]
    pub current_ata: Account<'info, TokenAccount>,

    /// New owner's ATA — created if it does not already exist
    #[account(
        init_if_needed,
        payer = current_owner,
        associated_token::mint = mint,
        associated_token::authority = new_owner
    )]
    pub new_ata: Account<'info, TokenAccount>,

    /// CHECK: Program PDA used as freeze/thaw authority
    #[account(
        seeds = [AUTHORITY_SEED],
        bump
    )]
    pub item_authority: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}