use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{Mint, TokenAccount};
use game_shared::{
    GameError, GAME_CONFIG_SEED, RESOURCE_MINT_AUTH_SEED,
    mint_with_signer, require_cpi_authority, ResourceType,
};
use crate::state::GameConfig;

pub fn handler(
    ctx: Context<MintResource>,
    resource_type_raw: u8,
    amount: u64,
) -> Result<()> {
    let cfg = &ctx.accounts.game_config;
    require_cpi_authority(
        &ctx.accounts.caller_authority.key(),
        &[&cfg.search_program, &cfg.crafting_program],
    )?;

    let resource_type = ResourceType::try_from(resource_type_raw)?;
    require!(
        cfg.resource_mints[resource_type as usize] == ctx.accounts.mint.key(),
        GameError::InvalidResourceType
    );

    mint_with_signer(
        ctx.accounts.token_program.key(),
        ctx.accounts.mint.to_account_info(),
        ctx.accounts.recipient_ata.to_account_info(),
        ctx.accounts.mint_authority.to_account_info(),
        &[RESOURCE_MINT_AUTH_SEED, &[resource_type as u8], &[ctx.bumps.mint_authority]],
        amount,
    )?;

    Ok(())
}

#[derive(Accounts)]
#[instruction(resource_type: u8)]
pub struct MintResource<'info> {
    pub caller_authority: Signer<'info>,

    #[account(seeds = [GAME_CONFIG_SEED], bump = game_config.bump)]
    pub game_config: Account<'info, GameConfig>,

    /// CHECK: PDA derived from RESOURCE_MINT_AUTH_SEED + resource_type; address is verified by the seeds constraint.
    #[account(seeds = [RESOURCE_MINT_AUTH_SEED, &[resource_type]], bump)]
    pub mint_authority: UncheckedAccount<'info>,

    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub recipient_ata: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Program<'info, Token2022>,
}
