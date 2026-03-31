use anchor_lang::prelude::*;
use anchor_spl::{
    token::Token,
    token_interface::{Mint, TokenAccount, TokenInterface},
};
use game_shared::{ItemKind, MAGIC_TOKEN_AUTHORITY_SEED, MARKETPLACE_AUTHORITY_SEED};
use item_nft::{program::ItemNft, ItemMetadata};
use magic_token::program::MagicToken;
use resource_manager::GameConfig;

declare_id!("9V4twoe4BPyb7k6DbmfvMG9V2h6dLWZ7wngxos2pXj2");

#[program]
pub mod marketplace {
    use super::*;

    /// Burns the sold item NFT and pays fixed-price MagicToken to the seller.
    pub fn sell_item(ctx: Context<SellItem>) -> Result<()> {
        let item_kind = ItemKind::try_from(ctx.accounts.item_metadata.item_type)?;
        let price = ctx.accounts.game_config.item_prices[item_kind as usize];

        let marketplace_signer_seeds: &[&[u8]] = &[
            MARKETPLACE_AUTHORITY_SEED,
            &[ctx.bumps.marketplace_authority],
        ];
        let marketplace_signer = [marketplace_signer_seeds];

        item_nft::cpi::burn_item(CpiContext::new_with_signer(
            ctx.accounts.item_nft_program.to_account_info(),
            item_nft::cpi::accounts::BurnItem {
                caller_authority: ctx.accounts.marketplace_authority.to_account_info(),
                owner: ctx.accounts.owner.to_account_info(),
                item_metadata: ctx.accounts.item_metadata.to_account_info(),
                item_mint: ctx.accounts.item_mint.to_account_info(),
                owner_token_account: ctx.accounts.owner_item_token_account.to_account_info(),
                token_program: ctx.accounts.item_token_program.to_account_info(),
            },
            &marketplace_signer,
        ))?;

        magic_token::cpi::mint_magic_token(
            CpiContext::new_with_signer(
                ctx.accounts.magic_token_program.to_account_info(),
                magic_token::cpi::accounts::MintMagicToken {
                    caller_authority: ctx.accounts.marketplace_authority.to_account_info(),
                    owner: ctx.accounts.owner.to_account_info(),
                    game_config: ctx.accounts.game_config.to_account_info(),
                    magic_token_authority: ctx.accounts.magic_token_authority.to_account_info(),
                    magic_token_mint: ctx.accounts.magic_token_mint.to_account_info(),
                    recipient_token_account: ctx
                        .accounts
                        .owner_magic_token_account
                        .to_account_info(),
                    token_program: ctx.accounts.token_program.to_account_info(),
                },
                &marketplace_signer,
            ),
            price,
        )
    }
}

/// Accounts required to redeem an item NFT for MagicToken.
#[derive(Accounts)]
pub struct SellItem<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    /// CHECK: PDA signer used as the authorized marketplace caller for CPI checks.
    #[account(seeds = [MARKETPLACE_AUTHORITY_SEED], bump)]
    pub marketplace_authority: UncheckedAccount<'info>,
    pub game_config: Account<'info, GameConfig>,
    pub item_nft_program: Program<'info, ItemNft>,
    pub magic_token_program: Program<'info, MagicToken>,
    #[account(mut)]
    pub item_metadata: Account<'info, ItemMetadata>,
    #[account(mut)]
    pub item_mint: Account<'info, anchor_spl::token::Mint>,
    #[account(mut)]
    pub owner_item_token_account: Account<'info, anchor_spl::token::TokenAccount>,
    /// CHECK: PDA authority validated inside the magic token program.
    #[account(
        seeds = [MAGIC_TOKEN_AUTHORITY_SEED],
        bump,
        seeds::program = magic_token_program.key()
    )]
    pub magic_token_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub magic_token_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub owner_magic_token_account: InterfaceAccount<'info, TokenAccount>,
    pub item_token_program: Program<'info, Token>,
    pub token_program: Interface<'info, TokenInterface>,
}
