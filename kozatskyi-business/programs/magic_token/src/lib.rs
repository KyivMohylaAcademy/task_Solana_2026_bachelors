use std::str::FromStr;

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface};
use game_shared::{
    MAGIC_TOKEN_AUTHORITY_SEED, MARKETPLACE_AUTHORITY_SEED, MARKETPLACE_PROGRAM_ID_STR,
};
use resource_manager::GameConfig;

declare_id!("HJp4Mdz6KSffVHLFVppmAX4EmRni7YFWrMxVpp1b6E3B");

#[program]
pub mod magic_token {
    use super::*;

    /// Mints MagicToken only when invoked by the marketplace program.
    pub fn mint_magic_token(ctx: Context<MintMagicToken>, amount: u64) -> Result<()> {
        let marketplace_program_id = Pubkey::from_str(MARKETPLACE_PROGRAM_ID_STR)
            .map_err(|_| error!(MagicTokenError::UnauthorizedMintCaller))?;
        let expected_marketplace_authority =
            Pubkey::find_program_address(&[MARKETPLACE_AUTHORITY_SEED], &marketplace_program_id).0;
        require!(
            ctx.accounts.caller_authority.is_signer,
            MagicTokenError::UnauthorizedMintCaller
        );
        require_keys_eq!(
            ctx.accounts.caller_authority.key(),
            expected_marketplace_authority,
            MagicTokenError::UnauthorizedMintCaller
        );
        require_keys_eq!(
            ctx.accounts.magic_token_mint.key(),
            ctx.accounts.game_config.magic_token_mint,
            MagicTokenError::InvalidMagicTokenMint
        );
        require_keys_eq!(
            ctx.accounts.recipient_token_account.mint,
            ctx.accounts.magic_token_mint.key(),
            MagicTokenError::InvalidRecipientTokenAccount
        );
        require_keys_eq!(
            ctx.accounts.recipient_token_account.owner,
            ctx.accounts.owner.key(),
            MagicTokenError::InvalidRecipientTokenAccount
        );

        let signer_seeds: &[&[u8]] = &[
            MAGIC_TOKEN_AUTHORITY_SEED,
            &[ctx.bumps.magic_token_authority],
        ];
        let signer = [signer_seeds];
        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.magic_token_mint.to_account_info(),
                to: ctx.accounts.recipient_token_account.to_account_info(),
                authority: ctx.accounts.magic_token_authority.to_account_info(),
            },
            &signer,
        );

        mint_to(cpi_context, amount)
    }
}

/// Accounts required to mint MagicToken to an authorized recipient.
#[derive(Accounts)]
pub struct MintMagicToken<'info> {
    pub caller_authority: Signer<'info>,
    /// CHECK: The wallet owner is enforced via the recipient token account owner check.
    pub owner: UncheckedAccount<'info>,
    pub game_config: Account<'info, GameConfig>,
    /// CHECK: PDA authority derived from this program and used only for signing.
    #[account(seeds = [MAGIC_TOKEN_AUTHORITY_SEED], bump)]
    pub magic_token_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub magic_token_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub recipient_token_account: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

/// Errors returned by the MagicToken program.
#[error_code]
pub enum MagicTokenError {
    #[msg("Only the marketplace program may mint MagicToken.")]
    UnauthorizedMintCaller,
    #[msg("The supplied magic token mint does not match the game configuration.")]
    InvalidMagicTokenMint,
    #[msg("The supplied recipient token account does not match the owner or mint.")]
    InvalidRecipientTokenAccount,
}
