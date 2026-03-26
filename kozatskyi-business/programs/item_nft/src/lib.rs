use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    metadata::{
        create_master_edition_v3, create_metadata_accounts_v3, mpl_token_metadata::types::DataV2,
        CreateMasterEditionV3, CreateMetadataAccountsV3, Metadata,
    },
    token::{mint_to, Mint, MintTo, Token, TokenAccount},
};
use game_shared::{ItemKind, ITEM_METADATA_SEED};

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
}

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

/// Stores the on-chain linkage between a crafted item and its NFT mint.
#[account]
pub struct ItemMetadata {
    pub item_type: u8,
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}

impl ItemMetadata {
    pub const SPACE: usize = 8 + 1 + 32 + 32 + 1;
}
