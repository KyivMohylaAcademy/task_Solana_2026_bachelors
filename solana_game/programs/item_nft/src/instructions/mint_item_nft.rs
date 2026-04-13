use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    metadata::{
        create_master_edition_v3, create_metadata_accounts_v3,
        mpl_token_metadata::types::{Creator, DataV2},
        CreateMasterEditionV3, CreateMetadataAccountsV3, Metadata,
    },
    token::{Mint, Token, TokenAccount},
};
use game_shared::{
    GAME_CONFIG_SEED, ITEM_METADATA_SEED, ItemType,
    mint_with_signer, require_cpi_authority,
};
use resource_manager::GameConfig;
use crate::state::ItemMetadata;

const ITEM_MINT_AUTH_SEED: &[u8] = b"item_mint_authority";

/// Builds the Metaplex `DataV2` struct for a game item.
fn build_item_data(item_type: ItemType, uri: String, authority: Pubkey) -> DataV2 {
    DataV2 {
        name:                    item_type.name().to_string(),
        symbol:                  item_type.symbol().to_string(),
        uri,
        seller_fee_basis_points: 0,
        creators: Some(vec![Creator {
            address:  authority,
            verified: true,
            share:    100,
        }]),
        collection: None,
        uses:       None,
    }
}

pub fn handler(
    ctx: Context<MintItemNft>,
    item_type_raw: u8,
    uri: String,
) -> Result<()> {
    let cfg = &ctx.accounts.game_config;
    require_cpi_authority(
        &ctx.accounts.caller_authority.key(),
        &[&cfg.crafting_program],
    )?;

    let item_type = ItemType::try_from(item_type_raw)?;

    ctx.accounts.item_metadata.init(
        item_type_raw,
        ctx.accounts.recipient.key(),
        ctx.accounts.mint.key(),
        ctx.bumps.item_metadata,
    );

    let auth_bump = ctx.bumps.mint_authority;
    let seeds: &[&[u8]] = &[ITEM_MINT_AUTH_SEED, &[auth_bump]];

    mint_with_signer(
        ctx.accounts.token_program.key(),
        ctx.accounts.mint.to_account_info(),
        ctx.accounts.recipient_ata.to_account_info(),
        ctx.accounts.mint_authority.to_account_info(),
        seeds,
        1,
    )?;

    create_metadata_accounts_v3(
        CpiContext::new_with_signer(
            ctx.accounts.metadata_program.key(),
            CreateMetadataAccountsV3 {
                metadata:         ctx.accounts.nft_metadata.to_account_info(),
                mint:             ctx.accounts.mint.to_account_info(),
                mint_authority:   ctx.accounts.mint_authority.to_account_info(),
                payer:            ctx.accounts.payer.to_account_info(),
                update_authority: ctx.accounts.mint_authority.to_account_info(),
                system_program:   ctx.accounts.system_program.to_account_info(),
                rent:             ctx.accounts.rent.to_account_info(),
            },
            &[seeds],
        ),
        build_item_data(item_type, uri, ctx.accounts.mint_authority.key()),
        true,
        true,
        None,
    )?;

    create_master_edition_v3(
        CpiContext::new_with_signer(
            ctx.accounts.metadata_program.key(),
            CreateMasterEditionV3 {
                edition:          ctx.accounts.master_edition.to_account_info(),
                mint:             ctx.accounts.mint.to_account_info(),
                update_authority: ctx.accounts.mint_authority.to_account_info(),
                mint_authority:   ctx.accounts.mint_authority.to_account_info(),
                payer:            ctx.accounts.payer.to_account_info(),
                metadata:         ctx.accounts.nft_metadata.to_account_info(),
                token_program:    ctx.accounts.token_program.to_account_info(),
                system_program:   ctx.accounts.system_program.to_account_info(),
                rent:             ctx.accounts.rent.to_account_info()
            },
            &[seeds]
        ),
        Some(0)
    )?;

    msg!("NFT minted: {} ({})", item_type.name(), ctx.accounts.mint.key());

    Ok(())
}

#[derive(Accounts)]
#[instruction(item_type: u8)]
pub struct MintItemNft<'info> {
    pub caller_authority: Signer<'info>,

    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: Recipient wallet; only used as the ATA authority — no lamports are transferred to it directly.
    pub recipient: UncheckedAccount<'info>,

    #[account(
        seeds          = [GAME_CONFIG_SEED],
        bump           = game_config.bump,
        seeds::program = resource_manager::ID,
    )]
    pub game_config: Account<'info, GameConfig>,

    /// CHECK: PDA derived from ITEM_MINT_AUTH_SEED; its address is verified by the seeds constraint.
    #[account(seeds = [ITEM_MINT_AUTH_SEED], bump)]
    pub mint_authority: UncheckedAccount<'info>,

    #[account(
        init,
        payer              = payer,
        mint::decimals     = 0,
        mint::authority    = mint_authority,
        mint::freeze_authority = mint_authority,
    )]
    pub mint: Account<'info, Mint>,

    #[account(
        init_if_needed,
        payer                          = payer,
        associated_token::mint         = mint,
        associated_token::authority    = recipient,
    )]
    pub recipient_ata: Account<'info, TokenAccount>,

    #[account(
        init,
        payer  = payer,
        space  = 8 + ItemMetadata::INIT_SPACE,
        seeds  = [ITEM_METADATA_SEED, mint.key().as_ref()],
        bump,
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// CHECK: Metaplex NFT metadata account; created and validated by the Metaplex CPI.
    #[account(mut)]
    pub nft_metadata: UncheckedAccount<'info>,

    /// CHECK: Metaplex master edition account; created and validated by the Metaplex CPI.
    #[account(mut)]
    pub master_edition: UncheckedAccount<'info>,

    pub metadata_program:         Program<'info, Metadata>,
    pub token_program:            Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program:           Program<'info, System>,
    pub rent:                     Sysvar<'info, Rent>,
}
