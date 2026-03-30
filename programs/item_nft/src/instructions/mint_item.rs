use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount};
#[cfg(not(feature = "testing"))]
use mpl_token_metadata::{
    instructions::{
        CreateMasterEditionV3Cpi, CreateMasterEditionV3CpiAccounts,
        CreateMasterEditionV3InstructionArgs, CreateMetadataAccountV3Cpi,
        CreateMetadataAccountV3CpiAccounts, CreateMetadataAccountV3InstructionArgs,
    },
    types::DataV2,
};
use std::str::FromStr;

use crate::errors::ItemNftError;
use crate::state::*;

/// Мінтить NFT-предмет і записує його ончейн-метадані.
/// Викликається лише через CPI з програми `crafting`.
pub fn handler(ctx: Context<MintItem>, item_type: u8) -> Result<()> {
    msg!("mint_item: start");
    require!(
        (item_type as usize) < ITEM_TYPE_COUNT,
        ItemNftError::InvalidItemType
    );

    let crafting_program_id = Pubkey::from_str("DTZuLBfdaxkydrkw3XpuTFSpABa1aJyLiNxMgZePnW2N")
        .expect("valid crafting program id");
    let (expected_crafting_authority, _) =
        Pubkey::find_program_address(&[b"crafting_authority"], &crafting_program_id);
    require_keys_eq!(
        ctx.accounts.crafting_authority.key(),
        expected_crafting_authority,
        ItemNftError::UnauthorizedCaller
    );
    require!(
        ctx.accounts.crafting_authority.is_signer,
        ItemNftError::UnauthorizedCaller
    );

    let nft_authority_seeds: &[&[u8]] = &[NFT_AUTHORITY_SEED, &[ctx.bumps.nft_authority]];

    token::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.nft_mint.to_account_info(),
                to: ctx.accounts.nft_token_account.to_account_info(),
                authority: ctx.accounts.nft_authority.to_account_info(),
            },
            &[nft_authority_seeds],
        ),
        1,
    )?;
    msg!("mint_item: minted nft token");

    #[cfg(not(feature = "testing"))]
    {
        let metadata = DataV2 {
            name: ITEM_NAMES[item_type as usize].to_string(),
            symbol: ITEM_SYMBOLS[item_type as usize].to_string(),
            uri: ITEM_URIS[item_type as usize].to_string(),
            seller_fee_basis_points: 0,
            creators: None,
            collection: None,
            uses: None,
        };

        CreateMetadataAccountV3Cpi::new(
            &ctx.accounts.mpl_token_metadata_program.to_account_info(),
            CreateMetadataAccountV3CpiAccounts {
                metadata: &ctx.accounts.metadata_account.to_account_info(),
                mint: &ctx.accounts.nft_mint.to_account_info(),
                mint_authority: &ctx.accounts.nft_authority.to_account_info(),
                payer: &ctx.accounts.payer.to_account_info(),
                update_authority: (&ctx.accounts.nft_authority.to_account_info(), true),
                system_program: &ctx.accounts.system_program.to_account_info(),
                rent: Some(&ctx.accounts.rent.to_account_info()),
            },
            CreateMetadataAccountV3InstructionArgs {
                data: metadata,
                is_mutable: true,
                collection_details: None,
            },
        )
        .invoke_signed(&[nft_authority_seeds])?;

        CreateMasterEditionV3Cpi::new(
            &ctx.accounts.mpl_token_metadata_program.to_account_info(),
            CreateMasterEditionV3CpiAccounts {
                edition: &ctx.accounts.master_edition.to_account_info(),
                mint: &ctx.accounts.nft_mint.to_account_info(),
                update_authority: &ctx.accounts.nft_authority.to_account_info(),
                mint_authority: &ctx.accounts.nft_authority.to_account_info(),
                payer: &ctx.accounts.payer.to_account_info(),
                metadata: &ctx.accounts.metadata_account.to_account_info(),
                token_program: &ctx.accounts.token_program.to_account_info(),
                system_program: &ctx.accounts.system_program.to_account_info(),
                rent: Some(&ctx.accounts.rent.to_account_info()),
            },
            CreateMasterEditionV3InstructionArgs {
                max_supply: Some(0),
            },
        )
        .invoke_signed(&[nft_authority_seeds])?;
    }

    let item_metadata = &mut ctx.accounts.item_metadata;
    item_metadata.item_type = item_type;
    item_metadata.owner = ctx.accounts.owner.key();
    item_metadata.mint = ctx.accounts.nft_mint.key();
    item_metadata.bump = ctx.bumps.item_metadata;
    msg!("mint_item: stored item metadata");

    Ok(())
}

/// Акаунти інструкції `mint_item`.
#[derive(Accounts)]
#[instruction(item_type: u8)]
pub struct MintItem<'info> {
    /// Платник, який оплачує створення NFT та супутніх акаунтів.
    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: Власником NFT може бути будь-який акаунт.
    pub owner: UncheckedAccount<'info>,

    /// PDA програми `crafting`, який підписує CPI.
    pub crafting_authority: Signer<'info>,

    /// Новий mint-акаунт NFT-предмета.
    #[account(
        init,
        payer = payer,
        mint::decimals = 0,
        mint::authority = nft_authority,
        mint::freeze_authority = nft_authority,
    )]
    pub nft_mint: Box<Account<'info, Mint>>,

    /// ATA власника для отримання змінтованого NFT.
    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = nft_mint,
        associated_token::authority = owner,
    )]
    pub nft_token_account: Box<Account<'info, TokenAccount>>,

    /// CHECK: PDA цієї програми з правом мінту NFT.
    #[account(
        seeds = [NFT_AUTHORITY_SEED],
        bump
    )]
    pub nft_authority: UncheckedAccount<'info>,

    #[account(
        init,
        payer = payer,
        space = 8 + ItemMetadata::INIT_SPACE,
        seeds = [ITEM_METADATA_SEED, nft_mint.key().as_ref()],
        bump
    )]
    /// Ончейн-метадані предмета, що створюються разом з NFT.
    pub item_metadata: Box<Account<'info, ItemMetadata>>,

    /// CHECK: PDA metadata, який створює програма Metaplex.
    #[account(mut)]
    pub metadata_account: UncheckedAccount<'info>,

    /// CHECK: PDA master edition, який створює програма Metaplex.
    #[account(mut)]
    pub master_edition: UncheckedAccount<'info>,

    /// CHECK: Канонічна адреса програми Metaplex Token Metadata.
    #[account(address = mpl_token_metadata::ID)]
    pub mpl_token_metadata_program: UncheckedAccount<'info>,

    /// Програма SPL Token для мінту NFT.
    pub token_program: Program<'info, Token>,
    /// Програма ATA для створення токен-акаунта власника.
    pub associated_token_program: Program<'info, AssociatedToken>,
    /// Системна програма для створення акаунтів.
    pub system_program: Program<'info, System>,
    /// `Rent` sysvar, який використовує Metaplex під час створення метаданих.
    pub rent: Sysvar<'info, Rent>,
}
