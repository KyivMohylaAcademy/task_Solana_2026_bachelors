//! Instruction: Craft an NFT item by burning resources and minting a new NFT.
//!
//! ## CPI Chain (two cross-program calls):
//!
//! ```text
//! crafting::craft_item
//!   ├─ CPI #1: resource_manager::burn_resource (for each non-zero recipe ingredient)
//!   │   └─ Token-2022 Burn (player signs as token owner)
//!   └─ CPI #2: item_nft::create_item
//!       ├─ SPL Token MintTo (PDA signs as mint authority)
//!       └─ Metaplex CreateMetadataAccountsV3 (PDA signs)
//! ```
//!
//! ## remaining_accounts Pattern
//! Resource mints and player ATAs are passed via Anchor's `remaining_accounts` mechanism.
//! The handler iterates over the recipe, skipping resources with amount=0, and for each
//! non-zero ingredient reads 2 accounts from `remaining_accounts`: `[mint, player_ATA]`.
//! This allows variable-length account lists without changing the instruction signature.

use anchor_lang::prelude::*;
use anchor_spl::token::Token;
use anchor_spl::token_2022::Token2022;
use anchor_spl::metadata::Metadata;
use resource_manager::cpi::accounts::BurnResource;
use resource_manager::program::ResourceManager;
use resource_manager::{self, ResourceAuthority, RESOURCE_AUTHORITY_SEED};
use item_nft::cpi::accounts::CreateItem;
use item_nft::program::ItemNft;
use item_nft::{ItemNftAuthority, ITEM_NFT_AUTHORITY_SEED};

use crate::{
    constants::{RECIPES, ITEM_NAMES, ITEM_SYMBOLS},
    errors::CraftingError,
    events::ItemCrafted,
};

/// Handler: validates item_type, burns recipe resources via CPI, creates NFT via CPI.
pub fn craft_item_handler<'info>(
    ctx: Context<'_, '_, 'info, 'info, CraftItem<'info>>,
    item_type: u8,
    uri: String,
) -> Result<()> {
    require!(item_type < 4, CraftingError::InvalidItemType);

    let recipe = RECIPES[item_type as usize];

    // === PHASE 1: BURN RESOURCES (CPI to resource_manager) ===
    // Iterate over all 6 resource types; skip those not needed by this recipe.
    let remaining = &ctx.remaining_accounts;
    let mut remaining_idx = 0;

    for resource_id in 0..6u8 {
        let amount = recipe[resource_id as usize];
        if amount == 0 {
            continue;
        }

        // Ensure we have enough remaining_accounts pairs
        require!(
            remaining_idx + 1 < remaining.len(),
            CraftingError::InsufficientAccounts
        );

        // Each non-zero recipe ingredient needs 2 accounts: [mint, player_ATA]
        let mint_info = remaining[remaining_idx].clone();
        let ata_info = remaining[remaining_idx + 1].clone();
        remaining_idx += 2;

        // CPI: burn `amount` of this resource from the player's token account
        let cpi_accounts = BurnResource {
            resource_authority: ctx.accounts.resource_authority.to_account_info(),
            mint: mint_info,
            player_token_account: ata_info,
            player: ctx.accounts.player.to_account_info(),
            token_program: ctx.accounts.token_2022_program.to_account_info(),
        };
        let cpi_program = ctx.accounts.resource_manager_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        resource_manager::cpi::burn_resource(cpi_ctx, amount)?;
    }

    // === PHASE 2: CREATE NFT ITEM (CPI to item_nft) ===
    let name = ITEM_NAMES[item_type as usize].to_string();
    let symbol = ITEM_SYMBOLS[item_type as usize].to_string();

    let cpi_accounts = CreateItem {
        item_authority: ctx.accounts.item_authority.to_account_info(),
        mint: ctx.accounts.item_mint.to_account_info(),
        item_metadata: ctx.accounts.item_metadata.to_account_info(),
        owner_token_account: ctx.accounts.player_item_token_account.to_account_info(),
        owner: ctx.accounts.player.to_account_info(),
        metadata: ctx.accounts.metadata.to_account_info(),
        payer: ctx.accounts.player.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
        metadata_program: ctx.accounts.metadata_program.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        rent: ctx.accounts.rent.to_account_info(),
    };
    let cpi_program = ctx.accounts.item_nft_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    item_nft::cpi::create_item(cpi_ctx, item_type, name, symbol, uri)?;

    // Emit event for off-chain indexing
    emit!(ItemCrafted {
        player: ctx.accounts.player.key(),
        item_type,
        mint: ctx.accounts.item_mint.key(),
    });

    Ok(())
}

/// Accounts required by `craft_item`.
///
/// Also requires `remaining_accounts`: variable-length list of `[mint, ATA]` pairs
/// for each non-zero ingredient in the recipe.
#[derive(Accounts)]
#[instruction(item_type: u8)]
pub struct CraftItem<'info> {
    /// The player crafting the item — must be a `Signer` (owner check).
    /// Pays for the ItemMetadata PDA and signs the resource burn CPIs.
    #[account(mut)]
    pub player: Signer<'info>,

    /// ResourceAuthority PDA from resource_manager program.
    /// Verified via cross-program seed derivation. Passed to burn_resource CPI.
    #[account(
        seeds = [RESOURCE_AUTHORITY_SEED],
        bump = resource_authority.bump,
        seeds::program = resource_manager_program.key(),
    )]
    pub resource_authority: Account<'info, ResourceAuthority>,

    /// ItemNftAuthority PDA from item_nft program.
    /// Verified via cross-program seeds. Passed to create_item CPI.
    #[account(
        mut,
        seeds = [ITEM_NFT_AUTHORITY_SEED],
        bump = item_authority.bump,
        seeds::program = item_nft_program.key(),
    )]
    pub item_authority: Account<'info, ItemNftAuthority>,

    /// CHECK: SPL Token mint for the new NFT item. Pre-created by the client
    /// with decimals=0 and ItemNftAuthority as mint authority. Validated by item_nft CPI.
    #[account(mut)]
    pub item_mint: AccountInfo<'info>,

    /// CHECK: ItemMetadata PDA to be initialized by item_nft CPI.
    #[account(mut)]
    pub item_metadata: AccountInfo<'info>,

    /// CHECK: Player's ATA for the new NFT. Validated by item_nft CPI.
    #[account(mut)]
    pub player_item_token_account: AccountInfo<'info>,

    /// CHECK: Metaplex metadata account. Created by item_nft CPI.
    #[account(mut)]
    pub metadata: AccountInfo<'info>,

    /// resource_manager program — target of burn_resource CPI calls.
    pub resource_manager_program: Program<'info, ResourceManager>,
    /// item_nft program — target of create_item CPI call.
    pub item_nft_program: Program<'info, ItemNft>,
    /// Metaplex Token Metadata program — passed through to item_nft CPI.
    pub metadata_program: Program<'info, Metadata>,
    /// Standard SPL Token program — used by item_nft for NFT minting.
    pub token_program: Program<'info, Token>,
    /// Token-2022 program — used by resource_manager for resource burning.
    pub token_2022_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
