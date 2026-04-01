use anchor_lang::prelude::*;
use anchor_spl::token_interface::{burn, Burn, Mint, TokenAccount, TokenInterface};
use crate::constants::seeds::*;
use crate::errors::ResourceManagerError;
use crate::state::GameConfig;

pub fn burn_resource_handler(
    ctx: Context<BurnResource>,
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

    let cpi_accounts = Burn {
        mint: ctx.accounts.resource_mint.to_account_info(),
        from: ctx.accounts.owner_resource_ata.to_account_info(),
        authority: ctx.accounts.owner.to_account_info(),
    };

    let cpi_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
    );

    burn(cpi_ctx, amount)?;

    Ok(())
}

#[derive(Accounts)]
#[instruction(resource_type: u8)]
pub struct BurnResource<'info> {
    #[account(
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump
    )]
    pub game_config: Account<'info, GameConfig>,

    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(mut)]
    pub resource_mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub owner_resource_ata: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
}