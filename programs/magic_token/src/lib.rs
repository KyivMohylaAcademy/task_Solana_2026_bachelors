use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, MintTo, TokenAccount, TokenInterface};

declare_id!("DF3ZhazBVamb8oTNPv7TRk4S4AMqHv5ANa9DQiCaCuqD");

pub const MAGIC_CONFIG_SEED: &[u8] = b"magic_token_config";
pub const MAGIC_MINT_AUTHORITY_SEED: &[u8] = b"magic_token_mint_authority";
pub const CALLER_AUTHORITY_SEED: &[u8] = b"caller_authority";

#[program]
pub mod magic_token {
    use super::*;

    /// Initializes the MagicToken mint controlled by this program.
    pub fn initialize_magic_token(ctx: Context<InitializeMagicToken>) -> Result<()> {
        let config = &mut ctx.accounts.magic_token_config;
        config.admin = ctx.accounts.admin.key();
        config.mint = ctx.accounts.magic_token_mint.key();
        config.bump = ctx.bumps.magic_token_config;
        Ok(())
    }

    /// Mints MagicToken rewards after a marketplace sale.
    pub fn mint_magic(ctx: Context<MintMagic>, amount: u64) -> Result<()> {
        let expected_caller_authority = Pubkey::find_program_address(
            &[CALLER_AUTHORITY_SEED],
            &ctx.accounts.caller_program.key(),
        )
        .0;
        require_keys_eq!(
            expected_caller_authority,
            ctx.accounts.caller_authority.key(),
            MagicTokenError::InvalidCallerAuthority
        );
        require!(ctx.accounts.caller_authority.is_signer, MagicTokenError::MissingCallerSignature);
        require_keys_eq!(
            ctx.accounts.magic_token_config.mint,
            ctx.accounts.magic_token_mint.key(),
            MagicTokenError::InvalidMint
        );

        let signer_seeds: &[&[u8]] = &[MAGIC_MINT_AUTHORITY_SEED, &[ctx.bumps.magic_mint_authority]];
        let cpi_accounts = MintTo {
            mint: ctx.accounts.magic_token_mint.to_account_info(),
            to: ctx.accounts.destination_token_account.to_account_info(),
            authority: ctx.accounts.magic_mint_authority.to_account_info(),
        };
        let signer_binding = [signer_seeds];
        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            &signer_binding,
        );
        token_interface::mint_to(cpi_context, amount)
    }
}

/// Stores the mint address used by the marketplace reward flow.
#[account]
pub struct MagicTokenConfig {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}

impl MagicTokenConfig {
    pub const SPACE: usize = 32 + 32 + 1;
}

#[derive(Accounts)]
pub struct InitializeMagicToken<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        seeds = [MAGIC_CONFIG_SEED],
        bump,
        space = 8 + MagicTokenConfig::SPACE
    )]
    pub magic_token_config: Account<'info, MagicTokenConfig>,
    #[account(
        seeds = [MAGIC_MINT_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: PDA signer used as the MagicToken mint authority.
    pub magic_mint_authority: UncheckedAccount<'info>,
    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = magic_mint_authority,
        mint::freeze_authority = magic_mint_authority,
        mint::token_program = token_program
    )]
    pub magic_token_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MintMagic<'info> {
    pub magic_token_config: Account<'info, MagicTokenConfig>,
    #[account(executable)]
    /// CHECK: Executable calling program.
    pub caller_program: UncheckedAccount<'info>,
    /// CHECK: PDA signer derived by the calling program.
    pub caller_authority: UncheckedAccount<'info>,
    #[account(
        seeds = [MAGIC_MINT_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: PDA signer used as the MagicToken mint authority.
    pub magic_mint_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub magic_token_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub destination_token_account: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[error_code]
pub enum MagicTokenError {
    #[msg("Only the marketplace PDA may mint MagicToken.")]
    InvalidCallerAuthority,
    #[msg("The caller PDA must be a signer.")]
    MissingCallerSignature,
    #[msg("The supplied mint does not match the configured MagicToken mint.")]
    InvalidMint,
}
