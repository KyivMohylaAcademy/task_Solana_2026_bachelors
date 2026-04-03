use anchor_lang::{
    prelude::*,
    solana_program::program_pack::Pack,
    system_program::{self, CreateAccount},
};
use anchor_spl::{
    associated_token::{
        create_idempotent, get_associated_token_address_with_program_id, AssociatedToken,
        Create,
    },
    metadata::{
        create_master_edition_v3, create_metadata_accounts_v3, CreateMasterEditionV3,
        CreateMetadataAccountsV3,
    },
    token::{initialize_mint2, mint_to, InitializeMint2, MintTo, Token},
};
use game_common::{
    derive_foreign_authority, item_profile, CRAFTING_AUTHORITY_SEED, CRAFTING_ID,
    ITEM_AUTHORITY_SEED, ITEM_METADATA_SEED, ItemType,
};
use mpl_token_metadata::types::DataV2;

use crate::{errors::ItemNftError, state::ItemMetadata};

/// Accounts required for `crafting` to mint a Metaplex NFT item.
#[derive(Accounts)]
pub struct MintItemViaCrafting<'info> {
    /// Player receiving the newly crafted NFT and funding account allocations.
    #[account(mut)]
    pub user: Signer<'info>,
    /// PDA signer controlled by the crafting program.
    pub crafting_authority: Signer<'info>,
    #[account(
        seeds = [ITEM_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: This PDA is the sole mint and update authority for crafted item NFTs.
    pub item_authority: UncheckedAccount<'info>,
    /// Newly generated mint for the crafted NFT.
    #[account(mut)]
    pub item_mint: Signer<'info>,
    /// CHECK: This must be the user's ATA for the minted NFT and is created idempotently if needed.
    #[account(mut)]
    pub item_token_account: UncheckedAccount<'info>,
    #[account(
        init,
        payer = user,
        seeds = [ITEM_METADATA_SEED, item_mint.key().as_ref()],
        bump,
        space = 8 + ItemMetadata::INIT_SPACE
    )]
    pub item_metadata: Box<Account<'info, ItemMetadata>>,
    /// CHECK: Verified against the Metaplex metadata PDA derived from the mint.
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,
    /// CHECK: Verified against the Metaplex master edition PDA derived from the mint.
    #[account(mut)]
    pub master_edition: UncheckedAccount<'info>,
    /// CHECK: Must equal the Metaplex token metadata program ID.
    #[account(address = mpl_token_metadata::ID)]
    pub token_metadata_program: UncheckedAccount<'info>,
    /// SPL Token program used for NFT minting.
    pub token_program: Program<'info, Token>,
    /// Associated Token Program used for ATA creation.
    pub associated_token_program: Program<'info, AssociatedToken>,
    /// System program used to allocate mint PDA and ATA accounts.
    pub system_program: Program<'info, System>,
    /// Rent sysvar forwarded to Metaplex CPI helpers.
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(ctx: Context<MintItemViaCrafting>, item_type: u8) -> Result<()> {
    let parsed_item_type =
        ItemType::try_from(item_type).map_err(|_| error!(ItemNftError::InvalidItemType))?;
    let expected_crafting_authority =
        derive_foreign_authority(CRAFTING_AUTHORITY_SEED, &CRAFTING_ID).0;

    require_keys_eq!(
        ctx.accounts.crafting_authority.key(),
        expected_crafting_authority,
        ItemNftError::UnauthorizedCaller
    );

    let expected_metadata = Pubkey::find_program_address(
        &[
            b"metadata",
            mpl_token_metadata::ID.as_ref(),
            ctx.accounts.item_mint.key().as_ref(),
        ],
        &mpl_token_metadata::ID,
    )
    .0;
    require_keys_eq!(
        ctx.accounts.metadata.key(),
        expected_metadata,
        ItemNftError::InvalidMetadataPda
    );

    let expected_master_edition = Pubkey::find_program_address(
        &[
            b"metadata",
            mpl_token_metadata::ID.as_ref(),
            ctx.accounts.item_mint.key().as_ref(),
            b"edition",
        ],
        &mpl_token_metadata::ID,
    )
    .0;
    require_keys_eq!(
        ctx.accounts.master_edition.key(),
        expected_master_edition,
        ItemNftError::InvalidMasterEditionPda
    );
    let expected_item_token_account = get_associated_token_address_with_program_id(
        &ctx.accounts.user.key(),
        &ctx.accounts.item_mint.key(),
        &anchor_spl::token::spl_token::ID,
    );
    require_keys_eq!(
        ctx.accounts.item_token_account.key(),
        expected_item_token_account,
        ItemNftError::InvalidItemTokenAccount
    );

    let (name, symbol, uri) = item_profile(parsed_item_type);
    let data = DataV2 {
        name: name.to_string(),
        symbol: symbol.to_string(),
        uri: uri.to_string(),
        seller_fee_basis_points: 0,
        creators: None,
        collection: None,
        uses: None,
    };
    let signer_seeds: &[&[u8]] = &[ITEM_AUTHORITY_SEED, &[ctx.bumps.item_authority]];
    let signer = [signer_seeds];

    let mint_len = anchor_spl::token::spl_token::state::Mint::LEN;
    let create_mint_accounts = CreateAccount {
        from: ctx.accounts.user.to_account_info(),
        to: ctx.accounts.item_mint.to_account_info(),
    };
    let create_mint_ctx =
        CpiContext::new(ctx.accounts.system_program.to_account_info(), create_mint_accounts);
    system_program::create_account(
        create_mint_ctx,
        ctx.accounts.rent.minimum_balance(mint_len),
        mint_len as u64,
        &anchor_spl::token::spl_token::ID,
    )?;

    let initialize_mint_accounts = InitializeMint2 {
        mint: ctx.accounts.item_mint.to_account_info(),
    };
    let initialize_mint_ctx =
        CpiContext::new(ctx.accounts.token_program.to_account_info(), initialize_mint_accounts);
    initialize_mint2(
        initialize_mint_ctx,
        0,
        &ctx.accounts.item_authority.key(),
        Some(&ctx.accounts.item_authority.key()),
    )?;

    let ata_accounts = Create {
        payer: ctx.accounts.user.to_account_info(),
        associated_token: ctx.accounts.item_token_account.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
        mint: ctx.accounts.item_mint.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
    };
    let ata_ctx = CpiContext::new(
        ctx.accounts.associated_token_program.to_account_info(),
        ata_accounts,
    );
    create_idempotent(ata_ctx)?;

    let metadata_accounts = CreateMetadataAccountsV3 {
        metadata: ctx.accounts.metadata.to_account_info(),
        mint: ctx.accounts.item_mint.to_account_info(),
        mint_authority: ctx.accounts.item_authority.to_account_info(),
        payer: ctx.accounts.user.to_account_info(),
        update_authority: ctx.accounts.item_authority.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        rent: ctx.accounts.rent.to_account_info(),
    };
    let metadata_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_metadata_program.to_account_info(),
        metadata_accounts,
        &signer,
    );
    create_metadata_accounts_v3(metadata_ctx, data, false, true, None)?;

    let mint_accounts = MintTo {
        mint: ctx.accounts.item_mint.to_account_info(),
        to: ctx.accounts.item_token_account.to_account_info(),
        authority: ctx.accounts.item_authority.to_account_info(),
    };
    let mint_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        mint_accounts,
        &signer,
    );
    mint_to(mint_ctx, 1)?;

    let edition_accounts = CreateMasterEditionV3 {
        edition: ctx.accounts.master_edition.to_account_info(),
        mint: ctx.accounts.item_mint.to_account_info(),
        update_authority: ctx.accounts.item_authority.to_account_info(),
        mint_authority: ctx.accounts.item_authority.to_account_info(),
        payer: ctx.accounts.user.to_account_info(),
        metadata: ctx.accounts.metadata.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        rent: ctx.accounts.rent.to_account_info(),
    };
    let edition_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_metadata_program.to_account_info(),
        edition_accounts,
        &signer,
    );
    create_master_edition_v3(edition_ctx, Some(0))?;

    let item_metadata = &mut ctx.accounts.item_metadata;
    item_metadata.item_type = item_type;
    item_metadata.owner = ctx.accounts.user.key();
    item_metadata.mint = ctx.accounts.item_mint.key();
    item_metadata.bump = ctx.bumps.item_metadata;

    Ok(())
}
