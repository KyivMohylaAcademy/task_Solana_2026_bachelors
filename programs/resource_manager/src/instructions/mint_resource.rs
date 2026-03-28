use anchor_lang::prelude::*;
use anchor_spl::token_2022::{self, MintTo, Token2022};
use std::str::FromStr;

use crate::errors::ResourceError;
use crate::state::*;

/// Мінтить базові ресурси на токен-акаунт гравця.
/// Для авторизації CPI використовує PDA `mint_authority`.
pub fn handler(ctx: Context<MintResource>, resource_id: u8, amount: u64) -> Result<()> {
    require!(
        (resource_id as usize) < RESOURCE_COUNT,
        ResourceError::InvalidResourceId
    );

    let game_config = &ctx.accounts.game_config;
    require!(
        ctx.accounts.resource_mint.key() == game_config.resource_mints[resource_id as usize],
        ResourceError::InvalidResourceMint
    );
    let search_program_id = Pubkey::from_str("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnU")
        .expect("valid search program id");
    require_keys_eq!(
        ctx.accounts.search_authority.key(),
        Pubkey::find_program_address(&[b"search_authority"], &search_program_id).0,
        ResourceError::UnauthorizedCaller
    );
    require!(
        ctx.accounts.search_authority.is_signer,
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

    let bump = ctx.bumps.mint_authority;
    let authority_seeds: &[&[u8]] = &[b"mint_authority", &[bump]];
    let signer_seeds = &[authority_seeds];

    let cpi_accounts = MintTo {
        mint: ctx.accounts.resource_mint.to_account_info(),
        to: ctx.accounts.token_account.to_account_info(),
        authority: ctx.accounts.mint_authority.to_account_info(),
    };
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    );
    token_2022::mint_to(cpi_ctx, amount)?;

    msg!(
        "Minted {} of resource {} to {}",
        amount,
        RESOURCE_NAMES[resource_id as usize],
        ctx.accounts.token_account.key()
    );
    Ok(())
}

/// Акаунти інструкції `mint_resource`.
#[derive(Accounts)]
#[instruction(resource_id: u8)]
pub struct MintResource<'info> {
    /// Власник ресурсного акаунта, який підписує пошук.
    pub owner: Signer<'info>,

    /// PDA конфігурації гри для валідації адреси mint ресурсу.
    #[account(
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump,
    )]
    pub game_config: Account<'info, GameConfig>,

    /// CHECK: Валідність перевіряється через `GameConfig`, а далі акаунт парситься як Token-2022 mint.
    #[account(mut)]
    pub resource_mint: UncheckedAccount<'info>,

    /// CHECK: Токен-акаунт гравця, який парситься в обробнику як Token-2022 account.
    #[account(mut)]
    pub token_account: UncheckedAccount<'info>,

    /// CHECK: PDA, який виступає mint authority для ресурсів.
    #[account(
        seeds = [MINT_AUTHORITY_SEED],
        bump
    )]
    pub mint_authority: UncheckedAccount<'info>,

    /// PDA authority програми `search`, який має підписати CPI.
    pub search_authority: Signer<'info>,

    /// Програма Token-2022.
    pub token_program: Program<'info, Token2022>,
}
