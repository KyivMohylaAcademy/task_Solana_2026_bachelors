//! Instruction: Create a new NFT item.
//!
//! This instruction performs three actions in sequence:
//! 1. Creates an `ItemMetadata` PDA to record the item type, owner, and mint.
//! 2. Mints exactly 1 token (NFT) to the owner's token account using the
//!    `ItemNftAuthority` PDA as the mint authority.
//! 3. Creates Metaplex metadata (name, symbol, URI) attached to the mint,
//!    also signed by the PDA.
//!
//! The mint account must be pre-created client-side as a standard SPL Token
//! (not Token-2022) with decimals=0 and the ItemNftAuthority PDA as mint authority.
//! Called via CPI from the `crafting` program after resources are burned.

use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, MintTo};
use anchor_spl::metadata::{
    create_metadata_accounts_v3,
    CreateMetadataAccountsV3,
    Metadata,
};
use mpl_token_metadata::types::DataV2;

use crate::{
    constants::{ITEM_NFT_AUTHORITY_SEED, ITEM_METADATA_SEED, ITEM_TYPE_COUNT},
    errors::ItemNftError,
    state::{ItemNftAuthority, ItemMetadata},
};

/// Handler: validates item_type, stores metadata, mints the NFT, and writes Metaplex metadata.
pub fn create_item_handler(
    ctx: Context<CreateItem>,
    item_type: u8,
    name: String,
    symbol: String,
    uri: String,
) -> Result<()> {
    require!(item_type < ITEM_TYPE_COUNT, ItemNftError::InvalidItemType);

    // Store program-level metadata in the PDA
    let item_metadata = &mut ctx.accounts.item_metadata;
    item_metadata.item_type = item_type;
    item_metadata.owner = ctx.accounts.owner.key();
    item_metadata.mint = ctx.accounts.mint.key();
    item_metadata.bump = ctx.bumps.item_metadata;

    // Build PDA signer seeds for ItemNftAuthority
    let seeds = &[
        ITEM_NFT_AUTHORITY_SEED,
        &[ctx.accounts.item_authority.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    // Step 1: Mint exactly 1 token (NFT) to the owner's token account
    let cpi_accounts = MintTo {
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.owner_token_account.to_account_info(),
        authority: ctx.accounts.item_authority.to_account_info(),
    };
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    );
    token::mint_to(cpi_ctx, 1)?;

    // Step 2: Create Metaplex metadata (on-chain name, symbol, URI for the NFT)
    let data_v2 = DataV2 {
        name,
        symbol,
        uri,
        seller_fee_basis_points: 0,
        creators: None,
        collection: None,
        uses: None,
    };

    let cpi_accounts_metadata = CreateMetadataAccountsV3 {
        metadata: ctx.accounts.metadata.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        mint_authority: ctx.accounts.item_authority.to_account_info(),
        update_authority: ctx.accounts.item_authority.to_account_info(),
        payer: ctx.accounts.payer.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        rent: ctx.accounts.rent.to_account_info(),
    };
    let cpi_ctx_metadata = CpiContext::new_with_signer(
        ctx.accounts.metadata_program.to_account_info(),
        cpi_accounts_metadata,
        signer_seeds,
    );
    create_metadata_accounts_v3(cpi_ctx_metadata, data_v2, true, true, None)?;

    Ok(())
}

/// Accounts required by `create_item`.
#[derive(Accounts)]
#[instruction(item_type: u8)]
pub struct CreateItem<'info> {
    /// ItemNftAuthority PDA — acts as mint authority and Metaplex update authority.
    #[account(
        mut,
        seeds = [ITEM_NFT_AUTHORITY_SEED],
        bump = item_authority.bump,
    )]
    pub item_authority: Account<'info, ItemNftAuthority>,

    /// CHECK: Standard SPL Token mint (decimals=0), pre-created by the client.
    /// ItemNftAuthority must be set as its mint authority.
    #[account(mut)]
    pub mint: AccountInfo<'info>,

    /// Program-level metadata PDA for this item. Seeds: `["item_metadata", mint]`.
    /// Created here; closed when the item is burned.
    #[account(
        init,
        payer = payer,
        space = ItemMetadata::SIZE,
        seeds = [ITEM_METADATA_SEED, mint.key().as_ref()],
        bump,
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// CHECK: Owner's associated token account for this mint (receives the NFT).
    #[account(mut)]
    pub owner_token_account: AccountInfo<'info>,

    /// CHECK: The player who will own this item. Recorded in `ItemMetadata.owner`.
    pub owner: AccountInfo<'info>,

    /// CHECK: Metaplex metadata account, derived and created by the CPI call.
    #[account(mut)]
    pub metadata: AccountInfo<'info>,

    /// Transaction payer (usually the player). Must be a `Signer`.
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Standard SPL Token program (not Token-2022) — items use classic SPL Token.
    pub token_program: Program<'info, Token>,
    /// Metaplex Token Metadata program for creating on-chain metadata.
    pub metadata_program: Program<'info, Metadata>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
