use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{self, Mint, MintTo, TokenAccount};

declare_id!("EApme71CfjrdH4UEsTRwKVvCyoKDqTbByurUvZSvmp7U");

/// Program id of `marketplace` allowed to mint MagicToken.
pub const MARKETPLACE_PROGRAM_ID: Pubkey = pubkey!("EYUdhNpcBMk3qkxtpExJyCt3CfBsUN19qxDNRAmCuM7m");
/// PDA seed used by marketplace CPI signer.
pub const MARKETPLACE_AUTHORITY_SEED: &[u8] = b"marketplace-authority";
/// PDA seed for MagicToken mint authority.
pub const MAGIC_MINT_AUTHORITY_SEED: &[u8] = b"magic-mint-authority";

#[program]
pub mod magic_token {
    use super::*;

    /// Mints MagicToken after successful marketplace sale.
    pub fn mint_from_marketplace(ctx: Context<MintFromMarketplace>, amount: u64) -> Result<()> {
        require!(amount > 0, MagicTokenError::InvalidAmount);

        let expected_marketplace = Pubkey::find_program_address(
            &[MARKETPLACE_AUTHORITY_SEED],
            &MARKETPLACE_PROGRAM_ID,
        )
        .0;
        require_keys_eq!(
            ctx.accounts.authority.key(),
            expected_marketplace,
            MagicTokenError::UnauthorizedMint
        );
        require_keys_eq!(
            ctx.accounts.magic_mint.key(),
            ctx.accounts.game_config.magic_token_mint,
            MagicTokenError::InvalidMagicMint
        );
        require_keys_eq!(
            ctx.accounts.seller_magic_ata.owner,
            ctx.accounts.owner.key(),
            MagicTokenError::InvalidOwnerTokenAccount
        );
        require_keys_eq!(
            ctx.accounts.seller_magic_ata.mint,
            ctx.accounts.magic_mint.key(),
            MagicTokenError::InvalidOwnerTokenAccount
        );

        let authority_bump = ctx.bumps.magic_mint_authority;
        let signer_seeds: &[&[&[u8]]] = &[&[MAGIC_MINT_AUTHORITY_SEED, &[authority_bump]]];
        let mint_accounts = MintTo {
            mint: ctx.accounts.magic_mint.to_account_info(),
            to: ctx.accounts.seller_magic_ata.to_account_info(),
            authority: ctx.accounts.magic_mint_authority.to_account_info(),
        };
        let mint_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            mint_accounts,
            signer_seeds,
        );
        token_interface::mint_to(mint_ctx, amount)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct MintFromMarketplace<'info> {
    pub game_config: Account<'info, resource_manager::GameConfig>,
    #[account(mut)]
    pub magic_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub seller_magic_ata: InterfaceAccount<'info, TokenAccount>,
    /// CHECK: account key is used for owner checks.
    pub owner: UncheckedAccount<'info>,
    pub authority: Signer<'info>,
    /// CHECK: PDA authority for minting.
    #[account(seeds = [MAGIC_MINT_AUTHORITY_SEED], bump)]
    pub magic_mint_authority: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token2022>,
}

#[error_code]
pub enum MagicTokenError {
    #[msg("Amount must be greater than zero")]
    InvalidAmount,
    #[msg("Only marketplace may mint MagicToken")]
    UnauthorizedMint,
    #[msg("Invalid MagicToken mint")]
    InvalidMagicMint,
    #[msg("Player token account does not match required owner/mint")]
    InvalidOwnerTokenAccount,
}
