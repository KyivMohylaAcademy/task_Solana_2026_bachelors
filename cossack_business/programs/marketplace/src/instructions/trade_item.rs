use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TransferChecked};
use item_nft::state::ItemMetadata;

use crate::errors::MarketplaceError;
use crate::events::ItemTraded;

// =======================================================
// INSTRUCTION HANDLER
// =======================================================

/// Player-to-player trade: NFT (seller → buyer) for MagicToken (buyer → seller).
///
/// Flow
/// ────
/// 1. Validate that seller ≠ buyer.
/// 2. Validate that item_metadata records the seller as owner.
/// 3. Look up the item price from game_config.
/// 4. CPI → token_interface::transfer_checked  (MagicToken payment).
/// 5. CPI → item_nft::transfer_item            (NFT ownership transfer).
/// 6. Emit ItemTraded event.
pub fn handler(ctx: Context<TradeItem>) -> Result<()> {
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

    // ── 1. Transfer MagicToken: buyer → seller ────────────
    let transfer_accounts = TransferChecked {
        from: ctx.accounts.buyer_magic_ata.to_account_info(),
        mint: ctx.accounts.magic_mint.to_account_info(),
        to: ctx.accounts.seller_magic_ata.to_account_info(),
        authority: ctx.accounts.buyer.to_account_info(),
    };

    let transfer_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        transfer_accounts,
    );

    // decimals = 0 because MagicToken has no sub-unit precision
    token_interface::transfer_checked(transfer_ctx, item_price, 0)?;

    // ── 2. Transfer NFT: seller → buyer ───────────────────
    let transfer_cpi_accounts = item_nft::cpi::accounts::TransferItem {
        item_metadata: ctx.accounts.item_metadata.to_account_info(),
        current_owner: ctx.accounts.seller.to_account_info(),
        new_owner: ctx.accounts.buyer.to_account_info(),
        mint: ctx.accounts.nft_mint.to_account_info(),
        current_ata: ctx.accounts.seller_nft_ata.to_account_info(),
        new_ata: ctx.accounts.buyer_nft_ata.to_account_info(),
        item_authority: ctx.accounts.item_mint_authority.to_account_info(),
        token_program: ctx.accounts.nft_token_program.to_account_info(),
        associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
    };

    let transfer_cpi_ctx = CpiContext::new(
        ctx.accounts.item_nft_program.to_account_info(),
        transfer_cpi_accounts,
    );

    item_nft::cpi::transfer_item(transfer_cpi_ctx, ctx.accounts.buyer.key())?;

    // ── Emit event ────────────────────────────────────────
    emit!(ItemTraded {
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
pub struct TradeItem<'info> {
    /// The current NFT owner who is selling the item.
    #[account(mut)]
    pub seller: Signer<'info>,

    /// The buyer who pays MagicToken and receives the NFT.
    #[account(mut)]
    pub buyer: Signer<'info>,

    /// Shared game configuration that stores item prices.
    pub game_config: Account<'info, resource_manager::state::GameConfig>,

    /// On-chain metadata account for the NFT being traded.
    #[account(mut)]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// The SPL token mint representing the NFT (legacy token program).
    pub nft_mint: Account<'info, anchor_spl::token::Mint>,

    /// Seller's ATA holding the NFT (source of NFT transfer).
    #[account(mut)]
    pub seller_nft_ata: Account<'info, anchor_spl::token::TokenAccount>,

    /// Buyer's ATA that will receive the NFT (destination of NFT transfer).
    #[account(mut)]
    pub buyer_nft_ata: Account<'info, anchor_spl::token::TokenAccount>,

    /// item_nft program's mint-authority PDA — needed by transfer CPI.
    ///
    /// CHECK: verified via seeds derivation against item_nft program ID.
    #[account(
        seeds = [item_nft::constants::AUTHORITY_SEED],
        bump,
        seeds::program = item_nft::ID
    )]
    pub item_mint_authority: UncheckedAccount<'info>,

    /// MagicToken mint (Token-2022).
    pub magic_mint: InterfaceAccount<'info, Mint>,

    /// Seller's MagicToken ATA (receives payment).
    #[account(mut)]
    pub seller_magic_ata: InterfaceAccount<'info, TokenAccount>,

    /// Buyer's MagicToken ATA (source of payment).
    #[account(mut)]
    pub buyer_magic_ata: InterfaceAccount<'info, TokenAccount>,

    /// item_nft program.
    pub item_nft_program: Program<'info, item_nft::program::ItemNft>,

    /// Token-2022 program (used for MagicToken transfer).
    pub token_program: Program<'info, Token2022>,

    /// Legacy SPL token program (used for NFT transfer).
    pub nft_token_program: Program<'info, anchor_spl::token::Token>,

    /// Required by item_nft::transfer_item to init buyer's ATA if needed.
    pub associated_token_program: Program<'info, AssociatedToken>,

    /// Required by item_nft::transfer_item for potential account creation.
    pub system_program: Program<'info, System>,
}