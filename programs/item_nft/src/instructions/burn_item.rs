use anchor_lang::prelude::*;
#[cfg(feature = "testing")]
use anchor_spl::token::{self, Burn};
#[cfg(not(feature = "testing"))]
use mpl_token_metadata::instructions::{BurnV1Cpi, BurnV1CpiAccounts, BurnV1InstructionArgs};
use std::str::FromStr;

use crate::errors::ItemNftError;
use crate::state::*;

/// Спалює NFT-предмет і закриває пов'язаний `ItemMetadata`.
/// Викликається лише через CPI з програми `marketplace`.
pub fn handler(ctx: Context<BurnItem>) -> Result<()> {
    let marketplace_program_id = Pubkey::from_str("B6DQx2snK3Bq3bMJa8CpsvHjd13xn9DiHG4YaVT5RHMG")
        .expect("valid marketplace program id");
    let (expected_marketplace_authority, _) =
        Pubkey::find_program_address(&[b"marketplace_authority"], &marketplace_program_id);
    require_keys_eq!(
        ctx.accounts.marketplace_authority.key(),
        expected_marketplace_authority,
        ItemNftError::UnauthorizedCaller
    );
    require!(
        ctx.accounts.marketplace_authority.is_signer,
        ItemNftError::UnauthorizedCaller
    );

    #[cfg(feature = "testing")]
    {
        token::burn(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Burn {
                    mint: ctx.accounts.nft_mint.to_account_info(),
                    from: ctx.accounts.nft_token_account.to_account_info(),
                    authority: ctx.accounts.marketplace_authority.to_account_info(),
                },
            ),
            1,
        )?;
    }

    #[cfg(not(feature = "testing"))]
    {
        BurnV1Cpi::new(
            &ctx.accounts.mpl_token_metadata_program.to_account_info(),
            BurnV1CpiAccounts {
                authority: &ctx.accounts.marketplace_authority.to_account_info(),
                metadata: &ctx.accounts.metadata_account.to_account_info(),
                edition: Some(&ctx.accounts.master_edition.to_account_info()),
                mint: &ctx.accounts.nft_mint.to_account_info(),
                token: &ctx.accounts.nft_token_account.to_account_info(),
                master_edition: Some(&ctx.accounts.master_edition.to_account_info()),
                master_edition_mint: None,
                master_edition_token: None,
                edition_marker: None,
                token_record: None,
                collection_metadata: None,
                system_program: &ctx.accounts.system_program.to_account_info(),
                sysvar_instructions: &ctx.accounts.sysvar_instructions.to_account_info(),
                spl_token_program: &ctx.accounts.token_program.to_account_info(),
            },
            BurnV1InstructionArgs { amount: 1 },
        )
        .invoke()?;
    }

    Ok(())
}

/// Акаунти інструкції `burn_item`.
#[derive(Accounts)]
pub struct BurnItem<'info> {
    /// CHECK: Отримує rent після закриття акаунта `item_metadata`.
    #[account(mut)]
    pub refund_receiver: UncheckedAccount<'info>,

    /// Підписант від маркетплейсу, який авторизує спалення.
    pub marketplace_authority: Signer<'info>,

    /// CHECK: Валідність mint перевіряє Metaplex під час burn.
    #[account(mut)]
    pub nft_mint: UncheckedAccount<'info>,

    /// CHECK: Валідність токен-акаунта перевіряє Metaplex під час burn.
    #[account(mut)]
    pub nft_token_account: UncheckedAccount<'info>,

    /// CHECK: Валідність metadata PDA перевіряє Metaplex.
    #[account(mut)]
    pub metadata_account: UncheckedAccount<'info>,

    /// CHECK: Валідність master edition PDA перевіряє Metaplex.
    #[account(mut)]
    pub master_edition: UncheckedAccount<'info>,

    #[account(
        mut,
        close = refund_receiver,
        seeds = [ITEM_METADATA_SEED, nft_mint.key().as_ref()],
        bump = item_metadata.bump
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// CHECK: Канонічна адреса програми Metaplex Token Metadata.
    #[account(address = mpl_token_metadata::ID)]
    pub mpl_token_metadata_program: UncheckedAccount<'info>,

    /// CHECK: Sysvar instructions, який потрібен Metaplex для burn CPI.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::id())]
    pub sysvar_instructions: UncheckedAccount<'info>,

    /// CHECK: Канонічна адреса програми SPL Token.
    #[account(address = anchor_spl::token::ID)]
    pub token_program: UncheckedAccount<'info>,

    /// Системна програма, потрібна Metaplex під час burn CPI.
    pub system_program: Program<'info, System>,
}
