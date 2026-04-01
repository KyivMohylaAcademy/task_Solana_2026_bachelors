use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::metadata::{
    create_master_edition_v3, create_metadata_accounts_v3, mpl_token_metadata::types::DataV2,
    CreateMasterEditionV3, CreateMetadataAccountsV3, Metadata as MetadataProgram,
};
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount};

declare_id!("HwHFzeKMP3pCW2gEo4s1HTZ5camnjiAv7UjnrgrZ6Wfa");

/// Program id of `crafting` for mint authority checks.
pub const CRAFTING_PROGRAM_ID: Pubkey = pubkey!("dtxvpAKVWntxiLckJyX2CBuB7B3cFxqwSQsGQkd97kG");
/// Program id of `marketplace` for burn authority checks.
pub const MARKETPLACE_PROGRAM_ID: Pubkey = pubkey!("EYUdhNpcBMk3qkxtpExJyCt3CfBsUN19qxDNRAmCuM7m");

/// PDA seed for item metadata accounts.
pub const ITEM_METADATA_SEED: &[u8] = b"item-metadata";
/// PDA seed used by crafting to sign CPI calls.
pub const CRAFTING_AUTHORITY_SEED: &[u8] = b"crafting-authority";
/// PDA seed used by marketplace to sign CPI calls.
pub const MARKETPLACE_AUTHORITY_SEED: &[u8] = b"marketplace-authority";
/// PDA seed used as mint/freeze authority for item mints.
pub const ITEM_MINT_AUTHORITY_SEED: &[u8] = b"item-mint-authority";

#[program]
pub mod item_nft {
    use super::*;

    /// Mints NFT through crafting flow and creates Metaplex metadata.
    pub fn mint_item_via_crafting(
        ctx: Context<MintItemViaCrafting>,
        owner: Pubkey,
        item_type: u8,
        name: String,
        symbol: String,
        uri: String,
    ) -> Result<()> {
        let expected_crafting =
            Pubkey::find_program_address(&[CRAFTING_AUTHORITY_SEED], &CRAFTING_PROGRAM_ID).0;
        require_keys_eq!(
            ctx.accounts.authority.key(),
            expected_crafting,
            ItemNftError::UnauthorizedMint
        );
        require!(item_type < 4, ItemNftError::InvalidItemType);
        require!(!uri.trim().is_empty(), ItemNftError::InvalidUri);
        require!(
            ctx.accounts.owner_nft_ata.amount == 0,
            ItemNftError::OwnerAtaMustBeEmpty
        );
        require_keys_eq!(
            ctx.accounts.owner_nft_ata.owner,
            owner,
            ItemNftError::InvalidOwnerTokenAccount
        );
        require_keys_eq!(
            ctx.accounts.owner_nft_ata.mint,
            ctx.accounts.nft_mint.key(),
            ItemNftError::InvalidOwnerTokenAccount
        );

        validate_metadata_accounts(
            ctx.accounts.token_metadata_program.key(),
            ctx.accounts.nft_mint.key(),
            ctx.accounts.metadata_account.key(),
            ctx.accounts.master_edition_account.key(),
        )?;

        let mint_bump = ctx.bumps.mint_authority;
        let mint_signer_seeds: &[&[&[u8]]] = &[&[ITEM_MINT_AUTHORITY_SEED, &[mint_bump]]];

        let mint_cpi_accounts = MintTo {
            mint: ctx.accounts.nft_mint.to_account_info(),
            to: ctx.accounts.owner_nft_ata.to_account_info(),
            authority: ctx.accounts.mint_authority.to_account_info(),
        };
        let mint_cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            mint_cpi_accounts,
            mint_signer_seeds,
        );
        token::mint_to(mint_cpi_ctx, 1)?;

        let freeze_cpi_accounts = token::FreezeAccount {
            account: ctx.accounts.owner_nft_ata.to_account_info(),
            mint: ctx.accounts.nft_mint.to_account_info(),
            authority: ctx.accounts.mint_authority.to_account_info(),
        };
        let freeze_cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            freeze_cpi_accounts,
            mint_signer_seeds,
        );
        token::freeze_account(freeze_cpi_ctx)?;

        let data = DataV2 {
            name,
            symbol,
            uri,
            seller_fee_basis_points: 0,
            creators: None,
            collection: None,
            uses: None,
        };

        let metadata_cpi_accounts = CreateMetadataAccountsV3 {
            metadata: ctx.accounts.metadata_account.to_account_info(),
            mint: ctx.accounts.nft_mint.to_account_info(),
            mint_authority: ctx.accounts.mint_authority.to_account_info(),
            payer: ctx.accounts.payer.to_account_info(),
            update_authority: ctx.accounts.mint_authority.to_account_info(),
            system_program: ctx.accounts.system_program.to_account_info(),
            rent: ctx.accounts.rent.to_account_info(),
        };
        let metadata_cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_metadata_program.to_account_info(),
            metadata_cpi_accounts,
            mint_signer_seeds,
        );
        create_metadata_accounts_v3(metadata_cpi_ctx, data, true, true, None)?;

        let master_edition_cpi_accounts = CreateMasterEditionV3 {
            edition: ctx.accounts.master_edition_account.to_account_info(),
            mint: ctx.accounts.nft_mint.to_account_info(),
            update_authority: ctx.accounts.mint_authority.to_account_info(),
            mint_authority: ctx.accounts.mint_authority.to_account_info(),
            payer: ctx.accounts.payer.to_account_info(),
            metadata: ctx.accounts.metadata_account.to_account_info(),
            token_program: ctx.accounts.token_program.to_account_info(),
            system_program: ctx.accounts.system_program.to_account_info(),
            rent: ctx.accounts.rent.to_account_info(),
        };
        let master_edition_cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_metadata_program.to_account_info(),
            master_edition_cpi_accounts,
            mint_signer_seeds,
        );
        create_master_edition_v3(master_edition_cpi_ctx, Some(0))?;

        let metadata_account = &mut ctx.accounts.item_metadata;
        metadata_account.item_type = item_type;
        metadata_account.owner = owner;
        metadata_account.mint = ctx.accounts.nft_mint.key();
        metadata_account.token_account = ctx.accounts.owner_nft_ata.key();
        metadata_account.bump = ctx.bumps.item_metadata;

        Ok(())
    }

    /// Transfers NFT ownership between players with freeze/thaw control.
    pub fn transfer_item(ctx: Context<TransferItem>, new_owner: Pubkey) -> Result<()> {
        require_keys_eq!(
            ctx.accounts.item_metadata.owner,
            ctx.accounts.current_owner.key(),
            ItemNftError::InvalidOwner
        );
        require_keys_eq!(
            ctx.accounts.item_metadata.mint,
            ctx.accounts.nft_mint.key(),
            ItemNftError::InvalidMint
        );
        require!(
            new_owner != ctx.accounts.current_owner.key(),
            ItemNftError::TransferToCurrentOwner
        );
        require_keys_eq!(
            ctx.accounts.current_owner_nft_ata.owner,
            ctx.accounts.current_owner.key(),
            ItemNftError::InvalidOwnerTokenAccount
        );
        require_keys_eq!(
            ctx.accounts.current_owner_nft_ata.mint,
            ctx.accounts.nft_mint.key(),
            ItemNftError::InvalidOwnerTokenAccount
        );
        require_keys_eq!(
            ctx.accounts.new_owner_nft_ata.owner,
            new_owner,
            ItemNftError::InvalidOwnerTokenAccount
        );
        require_keys_eq!(
            ctx.accounts.new_owner_nft_ata.mint,
            ctx.accounts.nft_mint.key(),
            ItemNftError::InvalidOwnerTokenAccount
        );

        let mint_bump = ctx.bumps.mint_authority;
        let mint_signer_seeds: &[&[&[u8]]] = &[&[ITEM_MINT_AUTHORITY_SEED, &[mint_bump]]];

        let thaw_cpi_accounts = token::ThawAccount {
            account: ctx.accounts.current_owner_nft_ata.to_account_info(),
            mint: ctx.accounts.nft_mint.to_account_info(),
            authority: ctx.accounts.mint_authority.to_account_info(),
        };
        let thaw_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            thaw_cpi_accounts,
            mint_signer_seeds,
        );
        token::thaw_account(thaw_ctx)?;

        let transfer_cpi_accounts = token::TransferChecked {
            from: ctx.accounts.current_owner_nft_ata.to_account_info(),
            mint: ctx.accounts.nft_mint.to_account_info(),
            to: ctx.accounts.new_owner_nft_ata.to_account_info(),
            authority: ctx.accounts.current_owner.to_account_info(),
        };
        let transfer_ctx =
            CpiContext::new(ctx.accounts.token_program.to_account_info(), transfer_cpi_accounts);
        token::transfer_checked(transfer_ctx, 1, 0)?;

        let freeze_cpi_accounts = token::FreezeAccount {
            account: ctx.accounts.new_owner_nft_ata.to_account_info(),
            mint: ctx.accounts.nft_mint.to_account_info(),
            authority: ctx.accounts.mint_authority.to_account_info(),
        };
        let freeze_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            freeze_cpi_accounts,
            mint_signer_seeds,
        );
        token::freeze_account(freeze_ctx)?;

        ctx.accounts.item_metadata.owner = new_owner;
        ctx.accounts.item_metadata.token_account = ctx.accounts.new_owner_nft_ata.key();
        Ok(())
    }

    /// Burns NFT only during marketplace flow.
    pub fn burn_for_marketplace(ctx: Context<BurnForMarketplace>) -> Result<()> {
        let expected_marketplace = Pubkey::find_program_address(
            &[MARKETPLACE_AUTHORITY_SEED],
            &MARKETPLACE_PROGRAM_ID,
        )
        .0;
        require_keys_eq!(
            ctx.accounts.authority.key(),
            expected_marketplace,
            ItemNftError::UnauthorizedBurn
        );
        require_keys_eq!(
            ctx.accounts.item_metadata.owner,
            ctx.accounts.owner.key(),
            ItemNftError::InvalidOwner
        );
        require_keys_eq!(
            ctx.accounts.item_metadata.mint,
            ctx.accounts.nft_mint.key(),
            ItemNftError::InvalidMint
        );
        require_keys_eq!(
            ctx.accounts.owner_nft_ata.owner,
            ctx.accounts.owner.key(),
            ItemNftError::InvalidOwnerTokenAccount
        );
        require_keys_eq!(
            ctx.accounts.owner_nft_ata.mint,
            ctx.accounts.nft_mint.key(),
            ItemNftError::InvalidOwnerTokenAccount
        );

        let mint_bump = ctx.bumps.mint_authority;
        let mint_signer_seeds: &[&[&[u8]]] = &[&[ITEM_MINT_AUTHORITY_SEED, &[mint_bump]]];

        let thaw_cpi_accounts = token::ThawAccount {
            account: ctx.accounts.owner_nft_ata.to_account_info(),
            mint: ctx.accounts.nft_mint.to_account_info(),
            authority: ctx.accounts.mint_authority.to_account_info(),
        };
        let thaw_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            thaw_cpi_accounts,
            mint_signer_seeds,
        );
        token::thaw_account(thaw_ctx)?;

        let burn_cpi_accounts = token::Burn {
            mint: ctx.accounts.nft_mint.to_account_info(),
            from: ctx.accounts.owner_nft_ata.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        };
        let burn_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), burn_cpi_accounts);
        token::burn(burn_ctx, 1)?;

        let close_cpi_accounts = token::CloseAccount {
            account: ctx.accounts.owner_nft_ata.to_account_info(),
            destination: ctx.accounts.owner.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        };
        let close_ctx =
            CpiContext::new(ctx.accounts.token_program.to_account_info(), close_cpi_accounts);
        token::close_account(close_ctx)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct MintItemViaCrafting<'info> {
    #[account(
        init,
        payer = payer,
        space = 8 + ItemMetadata::LEN,
        seeds = [ITEM_METADATA_SEED, nft_mint.key().as_ref()],
        bump
    )]
    pub item_metadata: Account<'info, ItemMetadata>,
    #[account(
        init,
        payer = payer,
        mint::decimals = 0,
        mint::authority = mint_authority,
        mint::freeze_authority = mint_authority
    )]
    pub nft_mint: Account<'info, Mint>,
    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = nft_mint,
        associated_token::authority = owner
    )]
    pub owner_nft_ata: Account<'info, TokenAccount>,
    /// CHECK: PDA is validated in instruction body.
    #[account(mut)]
    pub metadata_account: UncheckedAccount<'info>,
    /// CHECK: PDA is validated in instruction body.
    #[account(mut)]
    pub master_edition_account: UncheckedAccount<'info>,
    /// CHECK: public key of logical owner.
    pub owner: UncheckedAccount<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub authority: Signer<'info>,
    /// CHECK: PDA mint authority.
    #[account(seeds = [ITEM_MINT_AUTHORITY_SEED], bump)]
    pub mint_authority: UncheckedAccount<'info>,
    pub token_metadata_program: Program<'info, MetadataProgram>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct TransferItem<'info> {
    #[account(mut)]
    pub item_metadata: Account<'info, ItemMetadata>,
    #[account(mut)]
    pub current_owner: Signer<'info>,
    /// CHECK: public key of new owner.
    pub new_owner: UncheckedAccount<'info>,
    pub nft_mint: Account<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = nft_mint,
        associated_token::authority = current_owner
    )]
    pub current_owner_nft_ata: Account<'info, TokenAccount>,
    #[account(
        init_if_needed,
        payer = current_owner,
        associated_token::mint = nft_mint,
        associated_token::authority = new_owner
    )]
    pub new_owner_nft_ata: Account<'info, TokenAccount>,
    /// CHECK: PDA mint/freeze authority.
    #[account(seeds = [ITEM_MINT_AUTHORITY_SEED], bump)]
    pub mint_authority: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct BurnForMarketplace<'info> {
    #[account(
        mut,
        close = owner
    )]
    pub item_metadata: Account<'info, ItemMetadata>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub nft_mint: Account<'info, Mint>,
    #[account(
        mut,
        associated_token::mint = nft_mint,
        associated_token::authority = owner
    )]
    pub owner_nft_ata: Account<'info, TokenAccount>,
    /// CHECK: PDA mint/freeze authority.
    #[account(seeds = [ITEM_MINT_AUTHORITY_SEED], bump)]
    pub mint_authority: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
}

/// Metadata account for crafted game items.
#[account]
pub struct ItemMetadata {
    pub item_type: u8,
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub token_account: Pubkey,
    pub bump: u8,
}

impl ItemMetadata {
    pub const LEN: usize = 1 + 32 + 32 + 32 + 1;
}

fn validate_metadata_accounts(
    metadata_program_id: Pubkey,
    mint: Pubkey,
    metadata_account: Pubkey,
    master_edition_account: Pubkey,
) -> Result<()> {
    let (expected_metadata, _) = Pubkey::find_program_address(
        &[b"metadata", metadata_program_id.as_ref(), mint.as_ref()],
        &metadata_program_id,
    );
    let (expected_edition, _) = Pubkey::find_program_address(
        &[
            b"metadata",
            metadata_program_id.as_ref(),
            mint.as_ref(),
            b"edition",
        ],
        &metadata_program_id,
    );

    require_keys_eq!(
        metadata_account,
        expected_metadata,
        ItemNftError::InvalidMetadataPda
    );
    require_keys_eq!(
        master_edition_account,
        expected_edition,
        ItemNftError::InvalidMasterEditionPda
    );

    Ok(())
}

#[error_code]
pub enum ItemNftError {
    #[msg("Item type must be in range 0..3")]
    InvalidItemType,
    #[msg("Only crafting program may mint items")]
    UnauthorizedMint,
    #[msg("Only marketplace program may burn items")]
    UnauthorizedBurn,
    #[msg("Item owner mismatch")]
    InvalidOwner,
    #[msg("Cannot transfer item to the same owner")]
    TransferToCurrentOwner,
    #[msg("Invalid mint account for item metadata")]
    InvalidMint,
    #[msg("Invalid owner token account")]
    InvalidOwnerTokenAccount,
    #[msg("Item URI cannot be empty")]
    InvalidUri,
    #[msg("Owner ATA must be empty before minting NFT")]
    OwnerAtaMustBeEmpty,
    #[msg("Invalid metadata PDA")]
    InvalidMetadataPda,
    #[msg("Invalid master edition PDA")]
    InvalidMasterEditionPda,
}
