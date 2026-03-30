use anchor_lang::prelude::*;
use anchor_spl::token_2022::{self, MintTo, Token2022};
use std::str::FromStr;

use crate::errors::MagicTokenError;

/// Мінтить `MagicToken` продавцю після успішного продажу на маркетплейсі.
pub fn handler(ctx: Context<MintMagicToken>, amount: u64) -> Result<()> {
    let marketplace_program_id = Pubkey::from_str("B6DQx2snK3Bq3bMJa8CpsvHjd13xn9DiHG4YaVT5RHMG")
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
    /// CHECK: В обробнику десеріалізується як mint SPL Token-2022.
    #[account(
        mut,
        seeds = [b"magic_mint"],
        bump
    )]
    pub magic_mint: UncheckedAccount<'info>,

    /// CHECK: В обробнику десеріалізується як токен-акаунт SPL Token-2022.
    #[account(mut)]
    pub token_account: UncheckedAccount<'info>,

    /// CHECK: PDA цієї програми з правом мінту `MagicToken`.
    #[account(
        seeds = [b"magic_authority"],
        bump
    )]
    pub magic_authority: UncheckedAccount<'info>,

    /// Підписант від маркетплейсу, який авторизує мінт винагороди.
    pub marketplace_authority: Signer<'info>,

    /// Програма SPL Token-2022.
    pub token_program: Program<'info, Token2022>,
}
