use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{Mint, TokenAccount};
use item_nft::state::ItemMetadata;

use crate::constants::MARKETPLACE_AUTHORITY_SEED;
use crate::errors::MarketplaceError;
use crate::events::ItemSold;

// =======================================================
// INSTRUCTION HANDLER
// =======================================================

/// Burns an NFT item and pays the seller in MagicToken.
///
/// Flow
/// ────
/// 1. Validate that seller ≠ buyer.
/// 2. Validate that the item_metadata records the seller as owner.
/// 3. Look up the item price from game_config.
/// 4. CPI → item_nft::burn_for_marketplace  (destroy NFT).
/// 5. CPI → magic_token::mint_from_marketplace (reward seller).
/// 6. Emit ItemSold event.
pub fn handler(ctx: Context<BuyItem>) -> Result<()> {
    // ── Guards ───────────────────────────────────────────
    require!(
        ctx.accounts.seller.key() != ctx.accounts.buyer.key(),
        MarketplaceError::SameUser
    );

    require_keys_eq!(
        ctx.accounts.item_metadata.owner,
        ctx.accounts.seller.key(),
        MarketplaceError::InvalidSeller
    );

    let item_type_index = ctx.accounts.item_metadata.item_type as usize;

    require!(item_type_index < 4, MarketplaceError::InvalidItemType);

    let item_price = ctx.accounts.game_config.item_prices[item_type_index];
    require!(item_price > 0, MarketplaceError::InvalidPrice);

    // ── PDA signer seeds ─────────────────────────────────
    let bump = ctx.bumps.marketplace_authority;
    let signer_seeds: &[&[&[u8]]] = &[&[MARKETPLACE_AUTHORITY_SEED, &[bump]]];

    // ── 1. Burn NFT via item_nft program ─────────────────
    let burn_cpi_accounts = item_nft::cpi::accounts::BurnItem {
        item_metadata: ctx.accounts.item_metadata.to_account_info(),
        owner: ctx.accounts.seller.to_account_info(),
        authority: ctx.accounts.marketplace_authority.to_account_info(),
        mint: ctx.accounts.nft_mint.to_account_info(),
        ata: ctx.accounts.seller_nft_ata.to_account_info(),
        item_authority: ctx.accounts.item_mint_authority.to_account_info(),
        token_program: ctx.accounts.nft_token_program.to_account_info(),
    };

    let burn_cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.item_nft_program.to_account_info(),
        burn_cpi_accounts,
        signer_seeds,
    );

    item_nft::cpi::burn_for_marketplace(burn_cpi_ctx)?;

    // ── 2. Mint MagicToken reward to seller ───────────────
    let mint_cpi_accounts = magic_token::cpi::accounts::MintFromMarketplace {
        game_config: ctx.accounts.game_config.to_account_info(),
        magic_mint: ctx.accounts.magic_mint.to_account_info(),
        recipient_magic_ata: ctx.accounts.seller_magic_ata.to_account_info(),
        owner: ctx.accounts.seller.to_account_info(),
        marketplace_signer: ctx.accounts.marketplace_authority.to_account_info(),
        magic_token_authority: ctx.accounts.magic_mint_authority.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
    };

    let mint_cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.magic_token_program.to_account_info(),
        mint_cpi_accounts,
        signer_seeds,
    );

    magic_token::cpi::mint_from_marketplace(mint_cpi_ctx, item_price)?;

    // ── Emit event ────────────────────────────────────────
    emit!(ItemSold {
        seller: ctx.accounts.seller.key(),
        buyer: ctx.accounts.buyer.key(),
        item_type: ctx.accounts.item_metadata.item_type,
        price: item_price,
    });

    Ok(())
}

// =======================================================
// ACCOUNTS
// =======================================================

#[derive(Accounts)]
pub struct BuyItem<'info> {
    /// The current NFT owner who is selling the item.
    #[account(mut)]
    pub seller: Signer<'info>,

    /// The purchasing party (must differ from seller).
    pub buyer: Signer<'info>,

    /// Shared game configuration that stores item prices.
    pub game_config: Account<'info, resource_manager::state::GameConfig>,

    /// On-chain metadata account for the NFT being sold.
    #[account(mut)]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// The SPL token mint representing the NFT (legacy token program).
    pub nft_mint: Account<'info, anchor_spl::token::Mint>,

    /// Seller's associated token account holding the NFT.
    #[account(mut)]
    pub seller_nft_ata: Account<'info, anchor_spl::token::TokenAccount>,

    /// Marketplace PDA — signs CPIs on behalf of this program.
    ///
    /// CHECK: verified via seeds derivation; no data is read from it.
    #[account(seeds = [MARKETPLACE_AUTHORITY_SEED], bump)]
    pub marketplace_authority: UncheckedAccount<'info>,

    /// item_nft program's mint-authority PDA — needed by burn CPI.
    ///
    /// CHECK: verified via seeds derivation against item_nft program ID.
    #[account(
        seeds = [item_nft::constants::AUTHORITY_SEED],
        bump,
        seeds::program = item_nft::ID
    )]
    pub item_mint_authority: UncheckedAccount<'info>,

    /// MagicToken mint (Token-2022).
    #[account(mut)]
    pub magic_mint: InterfaceAccount<'info, Mint>,

    /// Seller's MagicToken associated token account (receives reward).
    #[account(mut)]
    pub seller_magic_ata: InterfaceAccount<'info, TokenAccount>,

    /// magic_token program's mint-authority PDA — needed by mint CPI.
    ///
    /// CHECK: verified via seeds derivation against magic_token program ID.
    #[account(
        seeds = [magic_token::constants::MAGIC_TOKEN_AUTH_SEED],
        bump,
        seeds::program = magic_token::ID
    )]
    pub magic_mint_authority: UncheckedAccount<'info>,

    /// item_nft program.
    pub item_nft_program: Program<'info, item_nft::program::ItemNft>,

    /// magic_token program.
    pub magic_token_program: Program<'info, magic_token::program::MagicToken>,

    /// Token-2022 program (used for MagicToken).
    pub token_program: Program<'info, Token2022>,

    /// Legacy SPL token program (used for NFT mint/burn).
    pub nft_token_program: Program<'info, anchor_spl::token::Token>,
}