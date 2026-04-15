use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;

use crate::{
    constants::CRAFTING_AUTHORITY_SEED,
    errors::CraftingError,
    events::ItemCrafted,
    utils::{item_label, recipe_for},
};

// =========================================================
// Instruction handler
// =========================================================

/// Burns the required resources via resource_manager and mints
/// a new item NFT via item_nft.
pub fn handler<'info>(
    ctx: Context<'_, '_, '_, 'info, CraftItem<'info>>,
    item_type: u8,
    uri: String,
) -> Result<()> {
    // ----------------------------------------------------------
    // Input validation
    // ----------------------------------------------------------
    require!(item_type < 4, CraftingError::InvalidItemType);
    require!(!uri.trim().is_empty(), CraftingError::InvalidUri);

    // ----------------------------------------------------------
    // 1. RESOURCE CONSUMPTION  (resource_manager CPI)
    // ----------------------------------------------------------
    let recipe = recipe_for(item_type)?;

    let authority_bump = ctx.bumps.crafting_authority;
    let signer_seeds: &[&[&[u8]]] = &[&[CRAFTING_AUTHORITY_SEED, &[authority_bump]]];

    let burn_accounts = resource_manager::cpi::accounts::BurnResources {
        game_config:      ctx.accounts.game_config.to_account_info(),
        owner:            ctx.accounts.owner.to_account_info(),
        caller_authority: ctx.accounts.crafting_authority.to_account_info(),
        token_program:    ctx.accounts.resource_token_program.to_account_info(),
    };

    let burn_ctx = CpiContext::new_with_signer(
        ctx.accounts.resource_manager_program.to_account_info(),
        burn_accounts,
        signer_seeds,
    )
    .with_remaining_accounts(ctx.remaining_accounts.to_vec());

    resource_manager::cpi::consume_resources(burn_ctx, recipe)?;

    // ----------------------------------------------------------
    // 2. NFT MINTING  (item_nft CPI)
    // ----------------------------------------------------------
    let (item_name, item_symbol) = item_label(item_type)?;

    let mint_accounts = item_nft::cpi::accounts::MintItem {
        item_metadata:           ctx.accounts.item_metadata.to_account_info(),
        mint:                    ctx.accounts.mint.to_account_info(),
        ata:                     ctx.accounts.ata.to_account_info(),
        metadata:                ctx.accounts.metadata.to_account_info(),
        edition:                 ctx.accounts.edition.to_account_info(),
        recipient:               ctx.accounts.recipient.to_account_info(),
        payer:                   ctx.accounts.owner.to_account_info(),
        authority:               ctx.accounts.crafting_authority.to_account_info(),
        item_authority:          ctx.accounts.item_mint_authority.to_account_info(),
        token_metadata_program:  ctx.accounts.token_metadata_program.to_account_info(),
        token_program:           ctx.accounts.nft_token_program.to_account_info(),
        associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
        system_program:          ctx.accounts.system_program.to_account_info(),
        rent:                    ctx.accounts.rent.to_account_info(),
    };

    let mint_ctx = CpiContext::new_with_signer(
        ctx.accounts.item_nft_program.to_account_info(),
        mint_accounts,
        signer_seeds,
    );

    item_nft::cpi::mint_item_via_crafting(
        mint_ctx,
        ctx.accounts.recipient.key(),
        item_type,
        item_name,
        item_symbol,
        uri,
    )?;

    // ----------------------------------------------------------
    // 3. EVENT EMISSION
    // ----------------------------------------------------------
    emit!(ItemCrafted {
        owner:           ctx.accounts.owner.key(),
        mint:            ctx.accounts.mint.key(),
        item_type,
        consumed_recipe: recipe,
    });

    Ok(())
}

// =========================================================
// Accounts context
// =========================================================

#[derive(Accounts)]
pub struct CraftItem<'info> {
    // ----- signers / payers --------------------------------
    #[account(mut)]
    pub owner: Signer<'info>,

    // ----- external state ----------------------------------
    pub game_config: Account<'info, resource_manager::state::GameConfig>,

    // ----- PDAs --------------------------------------------

    /// CHECK: PDA signer used for CPI authorisation (validated via seeds).
    #[account(
        seeds = [CRAFTING_AUTHORITY_SEED],
        bump
    )]
    pub crafting_authority: UncheckedAccount<'info>,

    /// CHECK: PDA derived from item_nft program; validated internally by
    ///        that program on every CPI call.
    #[account(
        seeds = [item_nft::constants::AUTHORITY_SEED],
        bump,
        seeds::program = item_nft::ID
    )]
    pub item_mint_authority: UncheckedAccount<'info>,

    // ----- NFT accounts (created / managed by item_nft) ----

    /// CHECK: Created inside item_nft via CPI.
    #[account(mut)]
    pub item_metadata: UncheckedAccount<'info>,

    /// NFT mint keypair – must be a fresh account signed by the client.
    #[account(mut)]
    pub mint: Signer<'info>,

    /// CHECK: ATA created inside item_nft CPI.
    #[account(mut)]
    pub ata: UncheckedAccount<'info>,

    /// CHECK: Metaplex metadata PDA; derived and verified by Metaplex.
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,

    /// CHECK: Metaplex master-edition PDA; derived and verified by Metaplex.
    #[account(mut)]
    pub edition: UncheckedAccount<'info>,

    /// CHECK: NFT recipient wallet address.
    pub recipient: UncheckedAccount<'info>,

    // ----- programs ----------------------------------------

    /// CHECK: Metaplex Token Metadata program.
    pub token_metadata_program: UncheckedAccount<'info>,

    /// Token-2022 program used for NFT minting.
    pub nft_token_program: Program<'info, Token2022>,

    /// Token-2022 program used for resource burning.
    pub resource_token_program: Program<'info, Token2022>,

    /// CHECK: SPL Associated Token Account program.
    pub associated_token_program: UncheckedAccount<'info>,

    pub resource_manager_program:
        Program<'info, resource_manager::program::ResourceManager>,

    pub item_nft_program: Program<'info, item_nft::program::ItemNft>,

    pub system_program: Program<'info, System>,

    pub rent: Sysvar<'info, Rent>,
}