use anchor_lang::prelude::*;
use anchor_spl::token_2022::{self, MintTo, Token2022};
use std::str::FromStr;

use crate::errors::MagicTokenError;

/// Мінтить `MagicToken` продавцю після успішного продажу на маркетплейсі.
pub fn handler(ctx: Context<MintMagicToken>, amount: u64) -> Result<()> {
    let marketplace_program_id = Pubkey::from_str("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnX")
        .expect("valid marketplace program id");
    let (expected_marketplace_authority, _) =
        Pubkey::find_program_address(&[b"marketplace_authority"], &marketplace_program_id);
    require_keys_eq!(
        ctx.accounts.marketplace_authority.key(),
        expected_marketplace_authority,
        MagicTokenError::UnauthorizedCaller
    );
    require!(
        ctx.accounts.marketplace_authority.is_signer,
        MagicTokenError::UnauthorizedCaller
    );

    {
        let token_account_data = ctx.accounts.token_account.try_borrow_data()?;
        let token_account = spl_token_2022::extension::StateWithExtensions::<
            spl_token_2022::state::Account,
        >::unpack(&token_account_data)?;
        require_keys_eq!(
            token_account.base.mint,
            ctx.accounts.magic_mint.key(),
            MagicTokenError::InvalidTokenAccount
        );
    }

    let signer_seeds: &[&[u8]] = &[b"magic_authority", &[ctx.bumps.magic_authority]];
    let cpi_accounts = MintTo {
        mint: ctx.accounts.magic_mint.to_account_info(),
        to: ctx.accounts.token_account.to_account_info(),
        authority: ctx.accounts.magic_authority.to_account_info(),
    };
    let signer_binding = [signer_seeds];
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        &signer_binding,
    );
    token_2022::mint_to(cpi_ctx, amount)?;

    Ok(())
}

/// Акаунти інструкції `mint_magic_token`.
#[derive(Accounts)]
pub struct MintMagicToken<'info> {
    /// CHECK: Десеріалізується в обробнику як Token-2022 mint.
    #[account(
        mut,
        seeds = [b"magic_mint"],
        bump
    )]
    pub magic_mint: UncheckedAccount<'info>,

    /// CHECK: Десеріалізується в обробнику як Token-2022 token account.
    #[account(mut)]
    pub token_account: UncheckedAccount<'info>,

    /// CHECK: PDA mint authority, яким керує ця програма.
    #[account(
        seeds = [b"magic_authority"],
        bump
    )]
    pub magic_authority: UncheckedAccount<'info>,

    /// PDA authority маркетплейсу, який має підписати CPI.
    pub marketplace_authority: Signer<'info>,

    pub token_program: Program<'info, Token2022>,
}
