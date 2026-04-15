use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount};

use crate::constants::{AUTHORITY_SEED, MARKETPLACE_PROGRAM, MARKETPLACE_SEED};
use crate::errors::ItemError;
use crate::state::ItemMetadata;

/// Burns the NFT during a marketplace event (e.g. item consumed on purchase).
/// Restricted to the marketplace program authority PDA.
/// Performs: Thaw -> Burn -> Close ATA -> Close ItemMetadata
pub fn handler(ctx: Context<BurnItem>) -> Result<()> {
    // --- Authorization ---
    // Derive the expected marketplace authority PDA and verify the signer
    let (expected_marketplace_auth, _) =
        Pubkey::find_program_address(&[MARKETPLACE_SEED], &MARKETPLACE_PROGRAM);

    require_keys_eq!(
        ctx.accounts.authority.key(),
        expected_marketplace_auth,
        ItemError::UnauthorizedMarketplace
    );

    // --- State Validation ---
    let metadata = &ctx.accounts.item_metadata;

    // Owner in context must match the recorded owner
    require_keys_eq!(
        metadata.owner,
        ctx.accounts.owner.key(),
        ItemError::OwnerMismatch
    );

    // Mint in context must match the recorded mint
    require_keys_eq!(
        metadata.mint,
        ctx.accounts.mint.key(),
        ItemError::MintMismatch
    );

    // --- Signer Seeds ---
    let auth_bump = ctx.bumps.item_authority;
    let signer_seeds: &[&[&[u8]]] = &[&[AUTHORITY_SEED, &[auth_bump]]];

    // --- Step 1: Thaw the ATA ---
    // NFT is frozen between operations; must thaw before burning
    token::thaw_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        token::ThawAccount {
            account: ctx.accounts.ata.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            authority: ctx.accounts.item_authority.to_account_info(),
        },
        signer_seeds,
    ))?;

    // --- Step 2: Burn the NFT Token ---
    // Owner signs to authorize the burn
    token::burn(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            token::Burn {
                mint: ctx.accounts.mint.to_account_info(),
                from: ctx.accounts.ata.to_account_info(),
                authority: ctx.accounts.owner.to_account_info(),
            },
        ),
        1,
    )?;

    // --- Step 3: Close the Empty ATA ---
    // Reclaim lamports from the now-empty ATA back to the owner
    token::close_account(CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        token::CloseAccount {
            account: ctx.accounts.ata.to_account_info(),
            destination: ctx.accounts.owner.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        },
    ))?;

    // ItemMetadata account is closed via `close = owner` constraint
    // automatically returning lamports to the owner

    Ok(())
}

#[derive(Accounts)]
pub struct BurnItem<'info> {
    /// The item's on-chain metadata PDA — closed on burn, lamports returned to owner
    #[account(
        mut,
        close = owner
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// The NFT owner must sign to authorize burn and ATA close
    #[account(mut)]
    pub owner: Signer<'info>,

    /// Must be the marketplace program authority PDA — verified inside handler
    pub authority: Signer<'info>,

    /// The NFT mint account — supply decremented on burn
    #[account(mut)]
    pub mint: Account<'info, Mint>,

    /// Owner's ATA holding the NFT — thawed, burned, then closed
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = owner
    )]
    pub ata: Account<'info, TokenAccount>,

    /// CHECK: Program PDA used as thaw authority
    #[account(
        seeds = [AUTHORITY_SEED],
        bump
    )]
    pub item_authority: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
}