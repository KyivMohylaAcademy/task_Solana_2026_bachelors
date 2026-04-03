use anchor_lang::{
    prelude::*,
    solana_program::program_pack::Pack,
    system_program::{self, CreateAccount},
};
use anchor_spl::token_interface::{
    initialize_mint2,
    spl_token_2022,
    InitializeMint2,
    TokenInterface,
};
use game_common::{derive_magic_token_mint, MAGIC_AUTHORITY_SEED, MAGIC_TOKEN_MINT_SEED};

use crate::errors::MagicTokenError;

/// Accounts required to create the canonical MagicToken mint.
#[derive(Accounts)]
pub struct InitializeMagicToken<'info> {
    /// Admin funding the mint PDA allocation.
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        seeds = [MAGIC_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: This PDA is the only mint authority permitted for the reward token.
    pub magic_authority: UncheckedAccount<'info>,
    /// CHECK: Address is verified against the canonical MagicToken mint PDA and initialized manually.
    #[account(mut)]
    pub magic_token_mint: UncheckedAccount<'info>,
    #[account(address = spl_token_2022::ID)]
    /// Token-2022 program used to initialize the reward mint.
    pub token_program: Interface<'info, TokenInterface>,
    /// System program used to allocate the mint PDA.
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeMagicToken>) -> Result<()> {
    let (expected_mint, mint_bump) = derive_magic_token_mint();
    require_keys_eq!(
        ctx.accounts.magic_token_mint.key(),
        expected_mint,
        MagicTokenError::InvalidMagicTokenMint
    );

    let mint_len = spl_token_2022::state::Mint::LEN;
    let rent = Rent::get()?;
    let signer_seeds: &[&[u8]] = &[MAGIC_TOKEN_MINT_SEED, &[mint_bump]];
    let signer = [signer_seeds];

    let create_accounts = CreateAccount {
        from: ctx.accounts.admin.to_account_info(),
        to: ctx.accounts.magic_token_mint.to_account_info(),
    };
    let create_ctx = CpiContext::new_with_signer(
        ctx.accounts.system_program.to_account_info(),
        create_accounts,
        &signer,
    );
    system_program::create_account(
        create_ctx,
        rent.minimum_balance(mint_len),
        mint_len as u64,
        &spl_token_2022::ID,
    )?;

    let initialize_accounts = InitializeMint2 {
        mint: ctx.accounts.magic_token_mint.to_account_info(),
    };
    let initialize_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        initialize_accounts,
    );
    initialize_mint2(
        initialize_ctx,
        0,
        &ctx.accounts.magic_authority.key(),
        Some(&ctx.accounts.magic_authority.key()),
    )
}
