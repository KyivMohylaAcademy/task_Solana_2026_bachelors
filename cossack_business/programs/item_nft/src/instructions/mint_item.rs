use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::metadata::{
    create_master_edition_v3,
    create_metadata_accounts_v3,
    mpl_token_metadata::types::DataV2,
    CreateMasterEditionV3,
    CreateMetadataAccountsV3,
    Metadata as MetadataProgram,
};
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount};

use crate::constants::*;
use crate::errors::ItemError;
use crate::state::ItemMetadata;
use crate::utils::check_metaplex_accounts;

/// Mints a unique game item NFT and initializes its on-chain metadata.
/// Restricted to the crafting program authority PDA.
pub fn handler(
    ctx: Context<MintItem>,
    owner: Pubkey,
    item_type: u8,
    name: String,
    symbol: String,
    uri: String,
) -> Result<()> {
    // --- Authorization ---
    // Derive the expected crafting authority PDA and verify the signer
    let (expected_crafting_auth, _) =
        Pubkey::find_program_address(&[CRAFTING_SEED], &CRAFTING_PROGRAM);

    require_keys_eq!(
        ctx.accounts.authority.key(),
        expected_crafting_auth,
        ItemError::UnauthorizedCrafting
    );

    // --- Input Validation ---
    require!(item_type < 4, ItemError::InvalidItemCategory);
    require!(!uri.trim().is_empty(), ItemError::EmptyUri);

    // ATA must be empty before minting
    require!(ctx.accounts.ata.amount == 0, ItemError::AtaNotEmpty);

    // ATA must be owned by the provided owner pubkey
    require_keys_eq!(
        ctx.accounts.ata.owner,
        owner,
        ItemError::AtaOwnerMismatch
    );

    // ATA must correspond to this mint
    require_keys_eq!(
        ctx.accounts.ata.mint,
        ctx.accounts.mint.key(),
        ItemError::AtaMintMismatch
    );

    // --- Metaplex PDA Verification ---
    check_metaplex_accounts(
        ctx.accounts.token_metadata_program.key(),
        ctx.accounts.mint.key(),
        ctx.accounts.metadata.key(),
        ctx.accounts.edition.key(),
    )?;

    // --- Signer Seeds ---
    let auth_bump = ctx.bumps.item_authority;
    let signer_seeds: &[&[&[u8]]] = &[&[AUTHORITY_SEED, &[auth_bump]]];

    // --- Step 1: Mint 1 Token ---
    token::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.ata.to_account_info(),
                authority: ctx.accounts.item_authority.to_account_info(),
            },
            signer_seeds,
        ),
        1,
    )?;

    // --- Step 2: Freeze the ATA ---
    token::freeze_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        token::FreezeAccount {
            account: ctx.accounts.ata.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            authority: ctx.accounts.item_authority.to_account_info(),
        },
        signer_seeds,
    ))?;

    // --- Step 3: Create Metaplex Metadata Account ---
    let metadata_data = DataV2 {
        name,
        symbol,
        uri,
        seller_fee_basis_points: 0,
        creators: None,
        collection: None,
        uses: None,
    };

    create_metadata_accounts_v3(
        CpiContext::new_with_signer(
            ctx.accounts.token_metadata_program.to_account_info(),
            CreateMetadataAccountsV3 {
                metadata: ctx.accounts.metadata.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                mint_authority: ctx.accounts.item_authority.to_account_info(),
                payer: ctx.accounts.payer.to_account_info(),
                update_authority: ctx.accounts.item_authority.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
            signer_seeds,
        ),
        metadata_data,
        true,  // is_mutable
        true,  // update_authority_is_signer
        None,  // collection_details
    )?;

    // --- Step 4: Create Master Edition (supply = 0 means unlimited prints disabled) ---
    create_master_edition_v3(
        CpiContext::new_with_signer(
            ctx.accounts.token_metadata_program.to_account_info(),
            CreateMasterEditionV3 {
                edition: ctx.accounts.edition.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                update_authority: ctx.accounts.item_authority.to_account_info(),
                mint_authority: ctx.accounts.item_authority.to_account_info(),
                payer: ctx.accounts.payer.to_account_info(),
                metadata: ctx.accounts.metadata.to_account_info(),
                token_program: ctx.accounts.token_program.to_account_info(),
                system_program: ctx.accounts.system_program.to_account_info(),
                rent: ctx.accounts.rent.to_account_info(),
            },
            signer_seeds,
        ),
        Some(0), // max_supply = 0 (one-of-one)
    )?;

    // --- Populate On-Chain State ---
        // --- Populate On-Chain State ---
    let item_metadata = &mut ctx.accounts.item_metadata;
    item_metadata.item_type = item_type;
    item_metadata.owner = owner;
    item_metadata.mint = ctx.accounts.mint.key();
    item_metadata.ata = ctx.accounts.ata.key();
    item_metadata.bump = ctx.bumps.item_metadata;

    Ok(())
}

#[derive(Accounts)]
pub struct MintItem<'info> {
    /// On-chain metadata PDA for this item, seeded by mint address
    #[account(
        init,
        payer = payer,
        space = 8 + ItemMetadata::LEN,
        seeds = [ITEM_METADATA_SEED, mint.key().as_ref()],
        bump
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// The NFT mint account, authority delegated to item_authority PDA
    #[account(
        init,
        payer = payer,
        mint::decimals = 0,
        mint::authority = item_authority,
        mint::freeze_authority = item_authority
    )]
    pub mint: Account<'info, Mint>,

    /// The recipient's associated token account for this mint
    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = recipient
    )]
    pub ata: Account<'info, TokenAccount>,

    /// CHECK: Metaplex metadata PDA — validated in check_metaplex_accounts()
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,

    /// CHECK: Metaplex master edition PDA — validated in check_metaplex_accounts()
    #[account(mut)]
    pub edition: UncheckedAccount<'info>,

    /// CHECK: The recipient of the NFT, used only for ATA derivation
    pub recipient: UncheckedAccount<'info>,

    /// Fee payer for all account initializations
    #[account(mut)]
    pub payer: Signer<'info>,

    /// Must be the crafting program authority PDA — verified inside handler
    pub authority: Signer<'info>,

    /// CHECK: Program-owned PDA used as mint/freeze authority
    #[account(
        seeds = [AUTHORITY_SEED],
        bump
    )]
    pub item_authority: UncheckedAccount<'info>,

    pub token_metadata_program: Program<'info, MetadataProgram>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}