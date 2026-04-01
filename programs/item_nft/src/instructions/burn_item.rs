//! Instruction: Burn an NFT item.
//!
//! Burns the single token in the owner's account (supply 1 → 0) and closes the
//! `ItemMetadata` PDA, returning its rent lamports to the owner.
//! Called via CPI from the `marketplace` program when a player sells an item.
//!
//! Security: the `owner` must be a `Signer`, ensuring only the token holder
//! can authorize the burn (owner check).

use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, Burn};

use crate::{
    constants::{ITEM_NFT_AUTHORITY_SEED, ITEM_METADATA_SEED},
    state::{ItemNftAuthority, ItemMetadata},
};

/// Handler: burns 1 token and closes the ItemMetadata PDA.
pub fn burn_item_handler(ctx: Context<BurnItem>) -> Result<()> {
    // CPI to SPL Token: burn 1 NFT with owner as authority
    let cpi_accounts = Burn {
        mint: ctx.accounts.mint.to_account_info(),
        from: ctx.accounts.owner_token_account.to_account_info(),
        authority: ctx.accounts.owner.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
    );
    token::burn(cpi_ctx, 1)?;

    // The `item_metadata` account is closed automatically by the `close = owner`
    // constraint in the accounts struct — rent lamports are returned to the owner.

    Ok(())
}

/// Accounts required by `burn_item`.
#[derive(Accounts)]
pub struct BurnItem<'info> {
    /// ItemNftAuthority PDA — verified by seeds to confirm correct program context.
    #[account(
        seeds = [ITEM_NFT_AUTHORITY_SEED],
        bump = item_authority.bump,
    )]
    pub item_authority: Account<'info, ItemNftAuthority>,

    /// CHECK: The SPL Token mint for this NFT item.
    #[account(mut)]
    pub mint: AccountInfo<'info>,

    /// CHECK: The owner's associated token account holding the NFT.
    #[account(mut)]
    pub owner_token_account: AccountInfo<'info>,

    /// Owner of the item — must be a `Signer` (owner check).
    /// SPL Token Burn requires the token owner's signature.
    #[account(mut)]
    pub owner: Signer<'info>,

    /// ItemMetadata PDA for this mint. `close = owner` reclaims rent on burn.
    /// Seeds: `["item_metadata", mint]`.
    #[account(
        mut,
        seeds = [ITEM_METADATA_SEED, mint.key().as_ref()],
        bump = item_metadata.bump,
        close = owner,
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// Standard SPL Token program for the Burn CPI.
    pub token_program: Program<'info, Token>,
}
