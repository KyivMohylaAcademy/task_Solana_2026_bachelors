//! # Marketplace Program
//!
//! Allows players to sell crafted NFT items in exchange for MagicToken.
//!
//! ## Flow
//! 1. Player calls `list_item` to create a `Listing` PDA and escrow the NFT.
//! 2. A buyer calls `buy_item`:
//!    - The NFT is transferred to the buyer (or burned — see `BuyMode`).
//!    - MagicToken is minted to the seller via CPI to `magic_token`.
//! 3. The seller may call `cancel_listing` to reclaim the NFT before a sale.
//!
//! ## Security
//! - NFT burn/transfer is controlled through a PDA escrow authority.
//! - MagicToken minting is exclusively triggered here via CPI.

use anchor_lang::prelude::*;
use anchor_spl::{
    token_2022::Token2022,
    token_interface::{Mint, TokenAccount, transfer_checked, TransferChecked, burn, Burn},
};

declare_id!("BDKrQMuweGYVutuuvJ14yVicQfPNb6h8BmwfuNHJY8EB");

// ─────────────────────────────────────────────────────────────────────────────
// Constants
// ─────────────────────────────────────────────────────────────────────────────

pub const LISTING_SEED:   &[u8] = b"listing";
pub const ESCROW_SEED:    &[u8] = b"escrow_auth";
pub const ITEM_COUNT:     usize = 4;

/// Default item prices in MagicToken units if GameConfig is not found.
pub const DEFAULT_PRICES: [u64; ITEM_COUNT] = [10, 20, 30, 40];

// ─────────────────────────────────────────────────────────────────────────────
// Errors
// ─────────────────────────────────────────────────────────────────────────────

#[error_code]
pub enum MarketplaceError {
    #[msg("Only the listing owner can cancel")]
    NotListingOwner,
    #[msg("Invalid item type")]
    InvalidItemType,
    #[msg("Listing is no longer active")]
    ListingNotActive,
}

// ─────────────────────────────────────────────────────────────────────────────
// State
// ─────────────────────────────────────────────────────────────────────────────

/// Status of a marketplace listing.
#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq, InitSpace)]
pub enum ListingStatus {
    Active,
    Sold,
    Cancelled,
}

/// A marketplace listing escrow account.
#[account]
#[derive(InitSpace)]
pub struct Listing {
    /// Seller's wallet pubkey.
    pub seller: Pubkey,
    /// NFT mint address.
    pub nft_mint: Pubkey,
    /// Item type (0-3) used to look up the price.
    pub item_type: u8,
    /// MagicToken price agreed at listing time.
    pub price: u64,
    /// Current listing status.
    pub status: ListingStatus,
    /// PDA bump.
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// Program
// ─────────────────────────────────────────────────────────────────────────────

#[program]
pub mod marketplace {
    use super::*;

    /// List an NFT item for sale.
    ///
    /// Transfers the NFT into an escrow token account controlled by the
    /// `escrow_auth` PDA so the seller cannot transfer it away while listed.
    ///
    /// # Arguments
    /// * `item_type` – item recipe index (0-3), determines the price.
    /// * `price`     – MagicToken amount the seller wants to receive.
    pub fn list_item(ctx: Context<ListItem>, item_type: u8, price: u64) -> Result<()> {
        require!(item_type < ITEM_COUNT as u8, MarketplaceError::InvalidItemType);

        // Escrow the NFT
        transfer_checked(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                TransferChecked {
                    from:      ctx.accounts.seller_nft_ata.to_account_info(),
                    mint:      ctx.accounts.nft_mint.to_account_info(),
                    to:        ctx.accounts.escrow_nft_ata.to_account_info(),
                    authority: ctx.accounts.seller.to_account_info(),
                },
            ),
            1,
            0, // decimals
        )?;

        let listing       = &mut ctx.accounts.listing;
        listing.seller    = ctx.accounts.seller.key();
        listing.nft_mint  = ctx.accounts.nft_mint.key();
        listing.item_type = item_type;
        listing.price     = price;
        listing.status    = ListingStatus::Active;
        listing.bump      = ctx.bumps.listing;

        msg!(
            "Listed NFT {} for {} MagicToken",
            ctx.accounts.nft_mint.key(),
            price
        );
        Ok(())
    }

    /// Purchase a listed item.
    ///
    /// Burns the escrowed NFT and mints MagicToken to the seller via CPI.
    ///
    /// The buyer receives confirmation on-chain but does **not** receive the
    /// NFT (it is burned). This models a "consume" marketplace mechanic.
    pub fn buy_item(ctx: Context<BuyItem>) -> Result<()> {
        require!(
            ctx.accounts.listing.status == ListingStatus::Active,
            MarketplaceError::ListingNotActive
        );

        let price     = ctx.accounts.listing.price;
        let bump      = ctx.bumps.escrow_auth;
        let seeds: &[&[u8]] = &[ESCROW_SEED, &[bump]];
        let signer    = &[seeds];

        // Burn the escrowed NFT
        burn(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Burn {
                    mint:      ctx.accounts.nft_mint.to_account_info(),
                    from:      ctx.accounts.escrow_nft_ata.to_account_info(),
                    authority: ctx.accounts.escrow_auth.to_account_info(),
                },
                signer,
            ),
            1,
        )?;

        // CPI → magic_token::cpi_mint_magic  (seller receives MagicToken)
        let magic_cpi_ctx = CpiContext::new(
            ctx.accounts.magic_token_program.to_account_info(),
            magic_token::cpi::accounts::CpiMintMagic {
                mint_authority: ctx.accounts.magic_mint_authority.to_account_info(),
                magic_mint:     ctx.accounts.magic_mint.to_account_info(),
                destination:    ctx.accounts.seller_magic_ata.to_account_info(),
                token_program:  ctx.accounts.token_program.to_account_info(),
            },
        );
        magic_token::cpi::cpi_mint_magic(magic_cpi_ctx, price)?;

        ctx.accounts.listing.status = ListingStatus::Sold;
        msg!("Item sold — minted {} MagicToken to seller", price);
        Ok(())
    }

    /// Cancel an active listing and return the NFT to the seller.
    pub fn cancel_listing(ctx: Context<CancelListing>) -> Result<()> {
        require!(
            ctx.accounts.listing.seller == ctx.accounts.seller.key(),
            MarketplaceError::NotListingOwner
        );
        require!(
            ctx.accounts.listing.status == ListingStatus::Active,
            MarketplaceError::ListingNotActive
        );

        let bump     = ctx.bumps.escrow_auth;
        let seeds: &[&[u8]] = &[ESCROW_SEED, &[bump]];
        let signer   = &[seeds];

        transfer_checked(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                TransferChecked {
                    from:      ctx.accounts.escrow_nft_ata.to_account_info(),
                    mint:      ctx.accounts.nft_mint.to_account_info(),
                    to:        ctx.accounts.seller_nft_ata.to_account_info(),
                    authority: ctx.accounts.escrow_auth.to_account_info(),
                },
                signer,
            ),
            1,
            0,
        )?;

        ctx.accounts.listing.status = ListingStatus::Cancelled;
        msg!("Listing cancelled — NFT returned to seller");
        Ok(())
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Accounts
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct ListItem<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,

    pub nft_mint: InterfaceAccount<'info, Mint>,

    #[account(mut, token::mint = nft_mint, token::authority = seller)]
    pub seller_nft_ata: InterfaceAccount<'info, TokenAccount>,

    /// CHECK: PDA escrow authority.
    #[account(seeds = [ESCROW_SEED], bump)]
    pub escrow_auth: AccountInfo<'info>,

    #[account(
        init,
        payer          = seller,
        token::mint    = nft_mint,
        token::authority = escrow_auth,
    )]
    pub escrow_nft_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init,
        payer  = seller,
        space  = 8 + Listing::INIT_SPACE,
        seeds  = [LISTING_SEED, nft_mint.key().as_ref()],
        bump,
    )]
    pub listing: Account<'info, Listing>,

    pub token_program:  Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct BuyItem<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,

    pub nft_mint: InterfaceAccount<'info, Mint>,

    /// CHECK: escrow PDA authority.
    #[account(seeds = [ESCROW_SEED], bump)]
    pub escrow_auth: AccountInfo<'info>,

    #[account(mut, token::mint = nft_mint, token::authority = escrow_auth)]
    pub escrow_nft_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds  = [LISTING_SEED, nft_mint.key().as_ref()],
        bump   = listing.bump,
    )]
    pub listing: Account<'info, Listing>,

    /// CHECK: seller wallet (receives MagicToken).
    #[account(mut)]
    pub seller: AccountInfo<'info>,

    #[account(mut)]
    pub seller_magic_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub magic_mint: InterfaceAccount<'info, Mint>,

    /// CHECK: magic_token program PDA mint authority.
    pub magic_mint_authority: AccountInfo<'info>,

    /// CHECK: magic_token program.
    pub magic_token_program: AccountInfo<'info>,

    pub token_program:  Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CancelListing<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,

    pub nft_mint: InterfaceAccount<'info, Mint>,

    /// CHECK: escrow PDA authority.
    #[account(seeds = [ESCROW_SEED], bump)]
    pub escrow_auth: AccountInfo<'info>,

    #[account(mut, token::mint = nft_mint, token::authority = escrow_auth)]
    pub escrow_nft_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(mut, token::mint = nft_mint, token::authority = seller)]
    pub seller_nft_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds  = [LISTING_SEED, nft_mint.key().as_ref()],
        bump   = listing.bump,
    )]
    pub listing: Account<'info, Listing>,

    pub token_program:  Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}
