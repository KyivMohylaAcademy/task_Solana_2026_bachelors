use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{Mint, TokenAccount};
use game_shared::{
    mint_with_signer, require_cpi_authority, GAME_CONFIG_SEED, MAGIC_MINT_AUTH_SEED,
};
use resource_manager::GameConfig;

pub fn handler(ctx: Context<MintMagicToken>, amount: u64) -> Result<()> {
    let cfg = &ctx.accounts.game_config;
    require_cpi_authority(
        &ctx.accounts.caller_authority.key(),
        &[&cfg.marketplace_program],
    )?;

    mint_with_signer(
        ctx.accounts.token_program.key(),
        ctx.accounts.mint.to_account_info(),
        ctx.accounts.recipient_ata.to_account_info(),
        ctx.accounts.mint_authority.to_account_info(),
        &[MAGIC_MINT_AUTH_SEED, &[ctx.bumps.mint_authority]],
        amount,
    )?;
    msg!("Minted {} MagicToken", amount);
    
    Ok(())
}

#[derive(Accounts)]
pub struct MintMagicToken<'info> {
    pub caller_authority: Signer<'info>,

    #[account(
        seeds          = [GAME_CONFIG_SEED],
        bump           = game_config.bump,
        seeds::program = resource_manager::ID,
    )]
    pub game_config: Account<'info, GameConfig>,

    /// CHECK: PDA derived from MAGIC_MINT_AUTH_SEED; its address is verified by the seeds constraint.
    #[account(seeds = [MAGIC_MINT_AUTH_SEED], bump)]
    pub mint_authority: UncheckedAccount<'info>,

    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub recipient_ata: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Program<'info, Token2022>,
}
