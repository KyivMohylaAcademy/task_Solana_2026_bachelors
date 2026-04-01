use anchor_lang::prelude::*;
use anchor_spl::token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface};
use crate::constants::seeds::*;
use crate::errors::ResourceManagerError;
use crate::state::GameConfig;
pub fn mint_resource_handler(
    ctx: Context<MintResource>,
    resource_type: u8,
    amount: u64,
) -> Result<()> {
    require!((resource_type as usize) < 6, ResourceManagerError::InvalidResourceType);
    require!(amount > 0, ResourceManagerError::InvalidAmount);

    let expected_mint = ctx.accounts.game_config.resource_mints[resource_type as usize];
    require_keys_eq!(
        expected_mint,
        ctx.accounts.resource_mint.key(),
        ResourceManagerError::InvalidResourceMint
    );

    let resource_authority_bump = ctx.bumps.resource_authority;
    let signer_seeds: &[&[u8]] = &[
        RESOURCE_AUTHORITY_SEED,
        &[resource_authority_bump],
    ];
    let signer = &[signer_seeds];

    let cpi_accounts = MintTo {
        mint: ctx.accounts.resource_mint.to_account_info(),
        to: ctx.accounts.owner_resource_ata.to_account_info(),
        authority: ctx.accounts.resource_authority.to_account_info(),
    };

    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        signer,
    );

    mint_to(cpi_ctx, amount)?;

    Ok(())
}

#[derive(Accounts)]
#[instruction(resource_type: u8)]
pub struct MintResource<'info> {
    #[account(
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump,
        has_one = admin
    )]
    pub game_config: Account<'info, GameConfig>,

    pub admin: Signer<'info>,

    /// CHECK: PDA used only as mint authority for resource mints.
    #[account(
        seeds = [RESOURCE_AUTHORITY_SEED],
        bump
    )]
    pub resource_authority: UncheckedAccount<'info>,

    #[account(mut)]
    pub resource_mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub owner_resource_ata: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}