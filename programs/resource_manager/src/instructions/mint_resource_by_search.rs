use anchor_lang::prelude::*;
use anchor_spl::token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface};
use crate::constants::program_ids::SEARCH_PROGRAM_ID;
use crate::constants::seeds::*;
use crate::errors::ResourceManagerError;
use crate::state::GameConfig;

pub fn mint_resource_by_search_handler(
    ctx: Context<MintResourceBySearch>,
    resource_type: u8,
    amount: u64,
) -> Result<()> {
    require!((resource_type as usize) < 6, ResourceManagerError::InvalidResourceType);
    require!(amount > 0, ResourceManagerError::InvalidAmount);

    require_keys_eq!(
        ctx.accounts.search_program.key(),
        SEARCH_PROGRAM_ID,
        ResourceManagerError::InvalidSearchProgram
    );

    let expected_mint = ctx.accounts.game_config.resource_mints[resource_type as usize];
    require_keys_eq!(
        expected_mint,
        ctx.accounts.resource_mint.key(),
        ResourceManagerError::InvalidResourceMint
    );

    let authority_bump = ctx.bumps.resource_authority;
    let signer_seeds: &[&[u8]] = &[
        RESOURCE_AUTHORITY_SEED,
        &[authority_bump],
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
pub struct MintResourceBySearch<'info> {
    #[account(
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump
    )]
    pub game_config: Account<'info, GameConfig>,

    /// CHECK: validated by PDA seeds constraint for the provided search program
    #[account(
        seeds = [SEARCH_AUTHORITY_SEED],
        bump,
        seeds::program = search_program.key()
    )]
    pub search_authority: UncheckedAccount<'info>,

    /// CHECK: validated in handler against fixed search program id
    pub search_program: UncheckedAccount<'info>,

    /// CHECK: PDA used only as mint authority for resource mints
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