use std::str::FromStr;

use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    metadata::{
        create_master_edition_v3, create_metadata_accounts_v3, mpl_token_metadata::types::DataV2,
        CreateMasterEditionV3, CreateMetadataAccountsV3, Metadata,
    },
    token::{burn, mint_to, Burn, Mint, MintTo, Token, TokenAccount},
};
use game_shared::{
    ItemKind, ITEM_METADATA_SEED, MARKETPLACE_AUTHORITY_SEED, MARKETPLACE_PROGRAM_ID_STR,
};

declare_id!("93UReHmSA8sczSP1wjAPniSNuYkjErNaPxj1jkNbdfgU");

#[program]
pub mod item_nft {
    use super::*;

    /// Creates an item NFT, its metadata PDA and the Metaplex metadata/master edition accounts.
    pub fn create_item(ctx: Context<CreateItem>, item_type: u8) -> Result<()> {
        let item_kind = ItemKind::try_from(item_type)?;
        let item_metadata = &mut ctx.accounts.item_metadata;
        item_metadata.item_type = item_type;
        item_metadata.owner = ctx.accounts.owner.key();
        item_metadata.mint = ctx.accounts.item_mint.key();
        item_metadata.bump = ctx.bumps.item_metadata;

        let mint_key = ctx.accounts.item_mint.key();
        let signer_seeds: &[&[u8]] = &[
            ITEM_METADATA_SEED,
            mint_key.as_ref(),
            &[ctx.accounts.item_metadata.bump],
        ];
        let signer = [signer_seeds];

        mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.item_mint.to_account_info(),
                    to: ctx.accounts.owner_token_account.to_account_info(),
                    authority: ctx.accounts.item_metadata.to_account_info(),
                },
                &signer,
            ),
            1,
        )?;

        create_metadata_accounts_v3(
            CpiContext::new_with_signer(
                ctx.accounts.token_metadata_program.to_account_info(),
                CreateMetadataAccountsV3 {
                    metadata: ctx.accounts.metadata.to_account_info(),
                    mint: ctx.accounts.item_mint.to_account_info(),
                    mint_authority: ctx.accounts.item_metadata.to_account_info(),
                    payer: ctx.accounts.owner.to_account_info(),
                    update_authority: ctx.accounts.item_metadata.to_account_info(),
                    system_program: ctx.accounts.system_program.to_account_info(),
                    rent: ctx.accounts.rent.to_account_info(),
                },
                &signer,
            ),
            DataV2 {
                name: item_kind.name().to_string(),
                symbol: item_kind.symbol().to_string(),
                uri: item_kind.uri().to_string(),
                seller_fee_basis_points: 0,
                creators: None,
                collection: None,
                uses: None,
            },
            true,
            true,
            None,
        )?;

        create_master_edition_v3(
            CpiContext::new_with_signer(
                ctx.accounts.token_metadata_program.to_account_info(),
                CreateMasterEditionV3 {
                    edition: ctx.accounts.master_edition.to_account_info(),
                    mint: ctx.accounts.item_mint.to_account_info(),
                    update_authority: ctx.accounts.item_metadata.to_account_info(),
                    mint_authority: ctx.accounts.item_metadata.to_account_info(),
                    payer: ctx.accounts.owner.to_account_info(),
                    metadata: ctx.accounts.metadata.to_account_info(),
                    token_program: ctx.accounts.token_program.to_account_info(),
                    system_program: ctx.accounts.system_program.to_account_info(),
                    rent: ctx.accounts.rent.to_account_info(),
                },
                &signer,
            ),
            Some(0),
        )?;

        Ok(())
    }

    /// Burns an item NFT only when the request is routed through the marketplace program.
    pub fn burn_item(ctx: Context<BurnItem>) -> Result<()> {
        let marketplace_program_id = Pubkey::from_str(MARKETPLACE_PROGRAM_ID_STR)
            .map_err(|_| error!(ItemNftError::UnauthorizedBurnCaller))?;
        let expected_marketplace_authority =
            Pubkey::find_program_address(&[MARKETPLACE_AUTHORITY_SEED], &marketplace_program_id).0;
        require!(
            ctx.accounts.caller_authority.is_signer,
            ItemNftError::UnauthorizedBurnCaller
        );
        require_keys_eq!(
            ctx.accounts.caller_authority.key(),
            expected_marketplace_authority,
            ItemNftError::UnauthorizedBurnCaller
        );
        require_keys_eq!(
            ctx.accounts.item_metadata.mint,
            ctx.accounts.item_mint.key(),
            ItemNftError::InvalidItemMint
        );
        require_keys_eq!(
            ctx.accounts.owner_token_account.mint,
            ctx.accounts.item_mint.key(),
            ItemNftError::InvalidOwnerTokenAccount
        );
        require_keys_eq!(
            ctx.accounts.owner_token_account.owner,
            ctx.accounts.owner.key(),
            ItemNftError::InvalidOwnerTokenAccount
        );
        require_gte!(
            ctx.accounts.owner_token_account.amount,
            1,
            ItemNftError::MissingOwnedItem
        );

        burn(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Burn {
                    from: ctx.accounts.owner_token_account.to_account_info(),
                    mint: ctx.accounts.item_mint.to_account_info(),
                    authority: ctx.accounts.owner.to_account_info(),
                },
            ),
            1,
        )?;

        ctx.accounts.item_metadata.owner = Pubkey::default();

        Ok(())
    }
}

/// Accounts required to mint a new item NFT and its metadata accounts.
#[derive(Accounts)]
#[instruction(item_type: u8)]
pub struct CreateItem<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = ItemMetadata::SPACE,
        seeds = [ITEM_METADATA_SEED, item_mint.key().as_ref()],
        bump
    )]
    pub item_metadata: Account<'info, ItemMetadata>,
    #[account(
        init,
        payer = owner,
        mint::decimals = 0,
        mint::authority = item_metadata,
        mint::freeze_authority = item_metadata
    )]
    pub item_mint: Account<'info, Mint>,
    #[account(init, payer = owner, associated_token::mint = item_mint, associated_token::authority = owner)]
    pub owner_token_account: Account<'info, TokenAccount>,
    /// CHECK: Metaplex metadata PDA derived client-side.
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,
    /// CHECK: Metaplex master edition PDA derived client-side.
    #[account(mut)]
    pub master_edition: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_metadata_program: Program<'info, Metadata>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

/// Accounts required to burn an item NFT through marketplace authorization.
#[derive(Accounts)]
pub struct BurnItem<'info> {
    pub caller_authority: Signer<'info>,
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [ITEM_METADATA_SEED, item_mint.key().as_ref()],
        bump = item_metadata.bump
    )]
    pub item_metadata: Account<'info, ItemMetadata>,
    #[account(mut)]
    pub item_mint: Account<'info, Mint>,
    #[account(mut)]
    pub owner_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

/// Stores the on-chain linkage between a crafted item and its NFT mint.
#[account]
pub struct ItemMetadata {
    pub item_type: u8,
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}

impl ItemMetadata {
    /// Serialized account size including the Anchor discriminator.
    pub const SPACE: usize = 8 + 1 + 32 + 32 + 1;
}

/// Errors returned by the item NFT program.
#[error_code]
pub enum ItemNftError {
    #[msg("Only the marketplace program may burn item NFTs.")]
    UnauthorizedBurnCaller,
    #[msg("The supplied item mint does not match item metadata.")]
    InvalidItemMint,
    #[msg("The supplied owner token account does not match the NFT owner or mint.")]
    InvalidOwnerTokenAccount,
    #[msg("The owner does not hold the item NFT.")]
    MissingOwnedItem,
}
