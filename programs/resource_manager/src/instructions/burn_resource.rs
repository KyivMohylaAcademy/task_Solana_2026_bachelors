use anchor_lang::prelude::*;
use anchor_spl::token_2022::{self, Burn, Token2022};
use std::str::FromStr;

use crate::errors::ResourceError;
use crate::state::*;

/// Спалює базові ресурси з токен-акаунта гравця.
/// Підпис власника акаунта є обов'язковим.
pub fn handler(ctx: Context<BurnResource>, resource_id: u8, amount: u64) -> Result<()> {
    require!(
        (resource_id as usize) < RESOURCE_COUNT,
        ResourceError::InvalidResourceId
    );

    let game_config = &ctx.accounts.game_config;
    require!(
        ctx.accounts.resource_mint.key() == game_config.resource_mints[resource_id as usize],
        ResourceError::InvalidResourceMint
    );
    let crafting_program_id = Pubkey::from_str("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnW")
        .expect("valid crafting program id");
    require_keys_eq!(
        ctx.accounts.crafting_authority.key(),
        Pubkey::find_program_address(&[b"crafting_authority"], &crafting_program_id).0,
        ResourceError::UnauthorizedCaller
    );
    require!(
        ctx.accounts.crafting_authority.is_signer,
        ResourceError::UnauthorizedCaller
    );

    {
        let token_account_data = ctx.accounts.token_account.try_borrow_data()?;
        let token_account = spl_token_2022::extension::StateWithExtensions::<
            spl_token_2022::state::Account,
        >::unpack(&token_account_data)?;
        require_keys_eq!(
            token_account.base.mint,
            ctx.accounts.resource_mint.key(),
            ResourceError::InvalidTokenAccount
        );
        require_keys_eq!(
            token_account.base.owner,
            ctx.accounts.owner.key(),
            ResourceError::InvalidTokenAccountOwner
        );
    }

    let cpi_accounts = Burn {
        mint: ctx.accounts.resource_mint.to_account_info(),
        from: ctx.accounts.token_account.to_account_info(),
        authority: ctx.accounts.owner.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    token_2022::burn(cpi_ctx, amount)?;

    msg!(
        "Burned {} of resource {} from {}",
        amount,
        RESOURCE_NAMES[resource_id as usize],
        ctx.accounts.owner.key()
    );
    Ok(())
}

/// Акаунти інструкції `burn_resource`.
#[derive(Accounts)]
#[instruction(resource_id: u8)]
pub struct BurnResource<'info> {
    /// Власник токен-акаунта, який підписує спалення.
    pub owner: Signer<'info>,

    /// PDA конфігурації гри для валідації адреси mint ресурсу.
    #[account(
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump,
    )]
    pub game_config: Account<'info, GameConfig>,

    /// CHECK: Валідність mint перевіряється в обробнику через `GameConfig`.
    #[account(mut)]
    pub resource_mint: UncheckedAccount<'info>,

    /// CHECK: Токен-акаунт гравця, який парситься в обробнику як Token-2022 account.
    #[account(mut)]
    pub token_account: UncheckedAccount<'info>,

    /// PDA authority програми `crafting`, який має підписати CPI.
    pub crafting_authority: Signer<'info>,

    /// Програма Token-2022.
    pub token_program: Program<'info, Token2022>,
}
