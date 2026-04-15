use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{self, Mint, MintTo, TokenAccount};
use resource_manager::state::GameConfig;

use crate::constants::{MAGIC_TOKEN_AUTH_SEED, MARKETPLACE_AUTH_SEED, MARKETPLACE_PROGRAM_ID};
use crate::errors::MagicTokenError;

pub fn handler(ctx: Context<MintFromMarketplace>, amount: u64) -> Result<()> {
    require!(amount > 0, MagicTokenError::InvalidAmount);

    // ===== verify marketplace CPI signer =====
    let expected_marketplace_signer = Pubkey::find_program_address(
        &[MARKETPLACE_AUTH_SEED],
        &MARKETPLACE_PROGRAM_ID,
    )
    .0;

    require_keys_eq!(
        ctx.accounts.marketplace_signer.key(),
        expected_marketplace_signer,
        MagicTokenError::UnauthorizedMint
    );

    // ===== validate mint matches global game config =====
    require_keys_eq!(
        ctx.accounts.magic_mint.key(),
        ctx.accounts.game_config.magic_token_mint,
        MagicTokenError::InvalidMagicMint
    );

    // ===== validate recipient ATA owner =====
    require_keys_eq!(
        ctx.accounts.recipient_magic_ata.owner,
        ctx.accounts.owner.key(),
        MagicTokenError::InvalidOwnerTokenAccount
    );

    // ===== validate recipient ATA mint =====
    require_keys_eq!(
        ctx.accounts.recipient_magic_ata.mint,
        ctx.accounts.magic_mint.key(),
        MagicTokenError::InvalidOwnerTokenAccount
    );

    // ===== CPI mint execution =====
    let bump = ctx.bumps.magic_token_authority;

    let signer_seeds: &[&[&[u8]]] = &[&[MAGIC_TOKEN_AUTH_SEED, &[bump]]];

    let cpi_accounts = MintTo {
        mint: ctx.accounts.magic_mint.to_account_info(),
        to: ctx.accounts.recipient_magic_ata.to_account_info(),
        authority: ctx.accounts.magic_token_authority.to_account_info(),
    };

    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    );

    token_interface::mint_to(cpi_ctx, amount)?;

    Ok(())
}

#[derive(Accounts)]
pub struct MintFromMarketplace<'info> {
    /// Shared game configuration from resource_manager
    pub game_config: Account<'info, GameConfig>,

    /// The MagicToken mint account (must match game_config)
    #[account(mut)]
    pub magic_mint: InterfaceAccount<'info, Mint>,

    /// Recipient's associated token account for MagicToken
    #[account(mut)]
    pub recipient_magic_ata: InterfaceAccount<'info, TokenAccount>,

    /// CHECK: Logical owner of the recipient token account.
    /// Used only for ATA ownership validation, not signing.
    pub owner: UncheckedAccount<'info>,

    /// CHECK: Must be the PDA signer derived from marketplace program.
    /// Validated manually inside the handler via find_program_address.
    pub marketplace_signer: Signer<'info>,

    /// CHECK: PDA derived from MAGIC_TOKEN_AUTH_SEED.
    /// Acts as the mint authority for MagicToken via CPI.
    #[account(seeds = [MAGIC_TOKEN_AUTH_SEED], bump)]
    pub magic_token_authority: UncheckedAccount<'info>,

    /// Token2022 program for CPI mint_to call
    pub token_program: Program<'info, Token2022>,
}