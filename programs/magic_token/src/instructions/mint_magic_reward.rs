use anchor_lang::prelude::*;
use anchor_spl::token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface};
use crate::constants::program_ids::MARKETPLACE_PROGRAM_ID;
use crate::constants::seeds::*;
use crate::errors::MagicTokenError;
use crate::state::MagicTokenConfig;
pub fn mint_magic_reward_handler(
    ctx: Context<MintMagicReward>,
    amount: u64,
) -> Result<()> {
    require!(amount > 0, MagicTokenError::InvalidRewardAmount);

    require_keys_eq!(
        ctx.accounts.marketplace_program.key(),
        MARKETPLACE_PROGRAM_ID,
        MagicTokenError::InvalidMarketplaceProgram
    );

    require_keys_eq!(
        ctx.accounts.magic_token_config.magic_token_mint,
        ctx.accounts.magic_token_mint.key(),
        MagicTokenError::InvalidMagicTokenMint
    );

    let authority_bump = ctx.bumps.magic_token_authority;
    let signer_seeds: &[&[u8]] = &[
        MAGIC_TOKEN_AUTHORITY_SEED,
        &[authority_bump],
    ];
    let signer = &[signer_seeds];

    let cpi_accounts = MintTo {
        mint: ctx.accounts.magic_token_mint.to_account_info(),
        to: ctx.accounts.owner_magic_token_ata.to_account_info(),
        authority: ctx.accounts.magic_token_authority.to_account_info(),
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
pub struct MintMagicReward<'info> {
    #[account(
        seeds = [MAGIC_TOKEN_CONFIG_SEED],
        bump = magic_token_config.bump
    )]
    pub magic_token_config: Account<'info, MagicTokenConfig>,

    /// CHECK: must be PDA signer of marketplace program
    #[account(
        seeds = [MARKETPLACE_AUTHORITY_SEED],
        bump,
        seeds::program = marketplace_program.key()
    )]
    pub marketplace_authority: UncheckedAccount<'info>,
    /// CHECK: validated in handler against fixed marketplace program id
    pub marketplace_program: UncheckedAccount<'info>,
    /// CHECK: PDA used only as mint authority
    #[account(
        seeds = [MAGIC_TOKEN_AUTHORITY_SEED],
        bump
    )]
    pub magic_token_authority: UncheckedAccount<'info>,

    #[account(mut)]
    pub magic_token_mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub owner_magic_token_ata: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}