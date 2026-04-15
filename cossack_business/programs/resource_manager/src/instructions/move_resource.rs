use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TransferChecked};

use crate::constants::CONFIG_SEED;
use crate::errors::ResourceManagerError;
use crate::helpers::{ensure_valid_resource, verify_token_account};
use crate::state::GameConfig;

#[derive(Accounts)]
pub struct TransferResource<'info> {
    #[account(
        seeds = [CONFIG_SEED],
        bump = game_config.bump
    )]
    pub game_config: Account<'info, GameConfig>,
    #[account(mut)]
    pub from_owner: Signer<'info>,
    /// CHECK: to_owner is only used as a pubkey reference
    pub to_owner: UncheckedAccount<'info>,
    #[account(mut)]
    pub resource_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub from_owner_resource_ata: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub to_owner_resource_ata: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Program<'info, Token2022>,
}

pub fn handler(
    ctx: Context<TransferResource>,
    idx: u8,
    qty: u64,
) -> Result<()> {
    require!(qty > 0, ResourceManagerError::InvalidAmount);
    ensure_valid_resource(idx)?;

    let cfg = &ctx.accounts.game_config;

    require_keys_eq!(
        ctx.accounts.resource_mint.key(),
        cfg.resource_mints[idx as usize],
        ResourceManagerError::InvalidResourceMint
    );

    verify_token_account(
        &ctx.accounts.from_owner_resource_ata,
        ctx.accounts.from_owner.key(),
        ctx.accounts.resource_mint.key(),
    )?;

    verify_token_account(
        &ctx.accounts.to_owner_resource_ata,
        ctx.accounts.to_owner.key(),
        ctx.accounts.resource_mint.key(),
    )?;

    let transfer_ctx = TransferChecked {
        from: ctx.accounts.from_owner_resource_ata.to_account_info(),
        mint: ctx.accounts.resource_mint.to_account_info(),
        to: ctx.accounts.to_owner_resource_ata.to_account_info(),
        authority: ctx.accounts.from_owner.to_account_info(),
    };

    token_interface::transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            transfer_ctx,
        ),
        qty,
        0,
    )?;

    Ok(())
}