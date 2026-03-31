use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface, MintTo};
use anchor_spl::token_interface;

declare_id!("65MBABwZm3zeeH2MPa7HcfTwz4GQKVv86tVGmhSRU4cP");

#[program]
pub mod magic_token {
    use super::*;

    /// Ініціалізація MagicToken конфігурації
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let config = &mut ctx.accounts.magic_config;
        config.admin = ctx.accounts.admin.key();
        config.mint = ctx.accounts.magic_mint.key();
        config.marketplace = Pubkey::default(); // встановлюється пізніше
        config.bump = ctx.bumps.magic_config;
        Ok(())
    }

    /// Встановлення адреси Marketplace (тільки адмін)
    pub fn set_marketplace(ctx: Context<SetMarketplace>, marketplace: Pubkey) -> Result<()> {
        ctx.accounts.magic_config.marketplace = marketplace;
        Ok(())
    }

    /// Мінт MagicToken — тільки через Marketplace (CPI)
    pub fn mint_magic_token(ctx: Context<MintMagicToken>, amount: u64) -> Result<()> {
    let config = &ctx.accounts.magic_config;
    
    require!(
        ctx.accounts.caller.key() == config.marketplace,
        MagicTokenError::OnlyMarketplace
    );

    let bump = config.bump;
    let seeds: &[&[u8]] = &[b"magic_config", &[bump]];
    let signer_seeds = &[seeds];

    token_interface::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.magic_mint.to_account_info(),
                to: ctx.accounts.recipient_token_account.to_account_info(),
                authority: ctx.accounts.magic_config.to_account_info(),
            },
            signer_seeds,
        ),
        amount,
    )?;

    Ok(())
}
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + MagicConfig::INIT_SPACE,
        seeds = [b"magic_config"],
        bump,
    )]
    pub magic_config: Account<'info, MagicConfig>,

    #[account(mut)]
    pub magic_mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetMarketplace<'info> {
    #[account(
        mut,
        seeds = [b"magic_config"],
        bump = magic_config.bump,
        has_one = admin,
    )]
    pub magic_config: Account<'info, MagicConfig>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct MintMagicToken<'info> {
    #[account(
        seeds = [b"magic_config"],
        bump = magic_config.bump,
    )]
    pub magic_config: Account<'info, MagicConfig>,

    #[account(mut)]
    pub magic_mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub recipient_token_account: InterfaceAccount<'info, TokenAccount>,

    pub caller: Signer<'info>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[account]
#[derive(InitSpace)]
pub struct MagicConfig {
    pub admin: Pubkey,
    pub mint: Pubkey,
    pub marketplace: Pubkey,
    pub bump: u8,
}

#[error_code]
pub enum MagicTokenError {
    #[msg("Тільки Marketplace може мінтити MagicToken")]
    OnlyMarketplace,
}