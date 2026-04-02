use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};
use crate::constants::seeds::*;
use crate::state::MagicTokenConfig;

pub fn initialize_magic_token_handler(ctx: Context<InitializeMagicToken>) -> Result<()> {
    let config = &mut ctx.accounts.magic_token_config;

    config.admin = ctx.accounts.admin.key();
    config.magic_token_mint = ctx.accounts.magic_token_mint.key();
    config.bump = ctx.bumps.magic_token_config;

    Ok(())
}

#[derive(Accounts)]
pub struct InitializeMagicToken<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = 8 + MagicTokenConfig::INIT_SPACE,
        seeds = [MAGIC_TOKEN_CONFIG_SEED],
        bump
    )]
    pub magic_token_config: Account<'info, MagicTokenConfig>,

    /// CHECK: PDA used only as mint authority
    #[account(
        seeds = [MAGIC_TOKEN_AUTHORITY_SEED],
        bump
    )]
    pub magic_token_authority: UncheckedAccount<'info>,

    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = magic_token_authority,
        mint::freeze_authority = magic_token_authority,
        mint::token_program = token_program,
        seeds = [MAGIC_TOKEN_MINT_SEED],
        bump
    )]
    pub magic_token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}