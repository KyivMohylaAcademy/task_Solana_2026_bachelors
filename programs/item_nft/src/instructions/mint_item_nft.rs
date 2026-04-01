use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface},
};

use crate::constants::seeds::*;
use crate::errors::ItemNftError;
use crate::state::ItemMetadata;

pub fn mint_item_nft_handler(
    ctx: Context<MintItemNft>,
    item_type: u8,
    item_nonce: u64,
) -> Result<()> {
    require!(item_type < 4, ItemNftError::InvalidItemType);

    let item_metadata = &mut ctx.accounts.item_metadata;

    item_metadata.item_type = item_type;
    item_metadata.owner = ctx.accounts.owner.key();
    item_metadata.mint = ctx.accounts.item_mint.key();
    item_metadata.bump = ctx.bumps.item_metadata;

    let nonce_bytes = item_nonce.to_le_bytes();
    let authority_bump = ctx.bumps.item_mint_authority;

    let signer_seeds: &[&[u8]] = &[
        ITEM_MINT_AUTHORITY_SEED,
        &[authority_bump],
    ];
    let signer = &[signer_seeds];

    let cpi_accounts = MintTo {
        mint: ctx.accounts.item_mint.to_account_info(),
        to: ctx.accounts.owner_item_ata.to_account_info(),
        authority: ctx.accounts.item_mint_authority.to_account_info(),
    };

    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        signer,
    );

    mint_to(cpi_ctx, 1)?;

    let _ = nonce_bytes;

    Ok(())
}

#[derive(Accounts)]
#[instruction(item_type: u8, item_nonce: u64)]
pub struct MintItemNft<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + ItemMetadata::INIT_SPACE,
        seeds = [ITEM_METADATA_SEED, item_mint.key().as_ref()],
        bump
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// CHECK: PDA used only as mint authority for item NFTs
    #[account(
        seeds = [ITEM_MINT_AUTHORITY_SEED],
        bump
    )]
    pub item_mint_authority: UncheckedAccount<'info>,

    #[account(
        init,
        payer = owner,
        mint::decimals = 0,
        mint::authority = item_mint_authority,
        mint::freeze_authority = item_mint_authority,
        mint::token_program = token_program,
        seeds = [ITEM_MINT_SEED, owner.key().as_ref(), &item_nonce.to_le_bytes()],
        bump
    )]
    pub item_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer = owner,
        associated_token::mint = item_mint,
        associated_token::authority = owner,
        associated_token::token_program = token_program,
    )]
    pub owner_item_ata: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}