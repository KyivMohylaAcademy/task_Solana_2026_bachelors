//! Instruction: Sell an NFT item on the marketplace for MagicToken.
//!
//! ## Flow
//! 1. Read the item's type from `ItemMetadata` and look up its price in `GameConfig.item_prices`.
//! 2. CPI to `item_nft::burn_item` — burns the NFT and closes the ItemMetadata PDA.
//! 3. CPI to `magic_token::mint_magic_token` — mints the price amount of MagicToken
//!    to the seller's Token-2022 account.
//! 4. Emit an `ItemSold` event.
//!
//! ## Security
//! - `seller: Signer` — the player must sign the transaction (owner check).
//! - `item_metadata.owner == seller` — verified via constraint, preventing
//!   a player from selling another player's item.
//! - `magic_token_mint == game_config.magic_token_mint` — ensures the correct
//!   MagicToken mint is used (prevents mint spoofing).
//! - `item_metadata` is verified via cross-program seed derivation from item_nft.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::sysvar::instructions as ix_sysvar;
use anchor_spl::token::Token;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{Mint as InterfaceMint, TokenAccount as InterfaceTokenAccount};
use item_nft::cpi::accounts::BurnItem;
use item_nft::program::ItemNft;
use item_nft::{ItemMetadata, ItemNftAuthority, ITEM_NFT_AUTHORITY_SEED, ITEM_METADATA_SEED};
use magic_token::cpi::accounts::MintMagicToken;
use magic_token::program::MagicToken;
use magic_token::{MagicTokenAuthority, MAGIC_TOKEN_AUTHORITY_SEED};

use crate::{
    constants::GAME_CONFIG_SEED,
    errors::MarketplaceError,
    events::ItemSold,
    state::GameConfig,
};

/// Handler: burns the item NFT and mints MagicToken reward to the seller.
pub fn sell_item_handler(ctx: Context<SellItem>) -> Result<()> {
    // Look up item price from GameConfig based on the item type
    let item_type = ctx.accounts.item_metadata.item_type;
    require!(
        (item_type as usize) < ctx.accounts.game_config.item_prices.len(),
        MarketplaceError::InvalidItemType
    );
    let price = ctx.accounts.game_config.item_prices[item_type as usize];

    // === CPI #1: Burn the NFT item via item_nft program ===
    // This burns the token (supply 1 → 0) and closes the ItemMetadata PDA
    let cpi_accounts_burn = BurnItem {
        item_authority: ctx.accounts.item_authority.to_account_info(),
        mint: ctx.accounts.item_mint.to_account_info(),
        owner_token_account: ctx.accounts.seller_item_token_account.to_account_info(),
        owner: ctx.accounts.seller.to_account_info(),
        item_metadata: ctx.accounts.item_metadata.to_account_info(),
        token_program: ctx.accounts.spl_token_program.to_account_info(),
    };
    let cpi_program_nft = ctx.accounts.item_nft_program.to_account_info();
    let cpi_ctx_burn = CpiContext::new(cpi_program_nft, cpi_accounts_burn);
    item_nft::cpi::burn_item(cpi_ctx_burn)?;

    // === CPI #2: Mint MagicToken reward to the seller ===
    // The magic_token program's PDA signs the MintTo operation
    let cpi_accounts_mint = MintMagicToken {
        magic_authority: ctx.accounts.magic_authority.to_account_info(),
        mint: ctx.accounts.magic_token_mint.to_account_info(),
        player_token_account: ctx.accounts.seller_magic_token_account.to_account_info(),
        token_program: ctx.accounts.token_2022_program.to_account_info(),
        instructions_sysvar: ctx.accounts.instructions_sysvar.to_account_info(),
    };
    let cpi_program_magic = ctx.accounts.magic_token_program.to_account_info();
    let cpi_ctx_mint = CpiContext::new(cpi_program_magic, cpi_accounts_mint);
    magic_token::cpi::mint_magic_token(cpi_ctx_mint, price)?;

    // Emit event for off-chain indexing
    emit!(ItemSold {
        seller: ctx.accounts.seller.key(),
        item_type,
        price,
        item_mint: ctx.accounts.item_mint.key(),
    });

    Ok(())
}

/// Accounts required by `sell_item`.
#[derive(Accounts)]
pub struct SellItem<'info> {
    /// GameConfig PDA — provides item prices and validates the MagicToken mint.
    #[account(
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump,
    )]
    pub game_config: Account<'info, GameConfig>,

    /// The seller — must be a `Signer` (owner check).
    /// Signs the burn CPI as the token owner.
    #[account(mut)]
    pub seller: Signer<'info>,

    /// ItemNftAuthority PDA from item_nft program. Cross-program seed verification.
    #[account(
        seeds = [ITEM_NFT_AUTHORITY_SEED],
        bump = item_authority.bump,
        seeds::program = item_nft_program.key(),
    )]
    pub item_authority: Account<'info, ItemNftAuthority>,

    /// CHECK: The NFT mint being sold. Validated by item_nft CPI.
    #[account(mut)]
    pub item_mint: AccountInfo<'info>,

    /// ItemMetadata PDA for this NFT — cross-program seed verification with item_nft.
    /// `constraint` ensures `item_metadata.owner == seller` (ownership check).
    #[account(
        mut,
        seeds = [ITEM_METADATA_SEED, item_mint.key().as_ref()],
        bump = item_metadata.bump,
        seeds::program = item_nft_program.key(),
        constraint = item_metadata.owner == seller.key() @ MarketplaceError::NotItemOwner,
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// CHECK: Seller's token account holding the NFT. Validated by item_nft CPI.
    #[account(mut)]
    pub seller_item_token_account: AccountInfo<'info>,

    /// MagicTokenAuthority PDA from magic_token program. Cross-program seed verification.
    #[account(
        seeds = [MAGIC_TOKEN_AUTHORITY_SEED],
        bump = magic_authority.bump,
        seeds::program = magic_token_program.key(),
    )]
    pub magic_authority: Account<'info, MagicTokenAuthority>,

    /// MagicToken mint — validated against `GameConfig.magic_token_mint`.
    /// Any SPL Token-2022 mint can serve as MagicToken by changing the config.
    #[account(
        mut,
        constraint = magic_token_mint.key() == game_config.magic_token_mint @ MarketplaceError::InvalidMagicTokenMint,
    )]
    pub magic_token_mint: InterfaceAccount<'info, InterfaceMint>,

    /// Seller's Token-2022 account that receives MagicToken payment.
    #[account(mut)]
    pub seller_magic_token_account: InterfaceAccount<'info, InterfaceTokenAccount>,

    /// item_nft program — target of burn_item CPI.
    pub item_nft_program: Program<'info, ItemNft>,
    /// magic_token program — target of mint_magic_token CPI.
    pub magic_token_program: Program<'info, MagicToken>,
    /// Standard SPL Token program — used by item_nft for NFT burn.
    pub spl_token_program: Program<'info, Token>,
    /// Token-2022 program — used by magic_token for MagicToken minting.
    pub token_2022_program: Program<'info, Token2022>,

    /// Instructions sysvar — passed through to `magic_token::mint_magic_token`
    /// so it can verify this CPI originates from the marketplace program.
    /// CHECK: Address is constrained to the Instructions sysvar ID.
    #[account(address = ix_sysvar::ID)]
    pub instructions_sysvar: AccountInfo<'info>,
}
