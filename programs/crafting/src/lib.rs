//! # Crafting Program
//!
//! Handles the creation of NFT items by burning the required resource tokens.
//!
//! ## Item Recipes
//! | ID | Item                     | Resources                                  |
//! |----|--------------------------|---------------------------------------------|
//! | 0  | Cossack Sabre            | 3× IRON + 1× WOOD + 1× LEATHER             |
//! | 1  | Elder Staff              | 2× WOOD + 1× GOLD + 1× DIAMOND             |
//! | 2  | Kharakter Armour (opt.)  | 4× LEATHER + 2× IRON + 1× GOLD             |
//! | 3  | Battle Bracelet (opt.)   | 4× IRON + 2× GOLD + 2× DIAMOND             |
//!
//! Resources are burned via CPI to the Token-2022 program.
//! NFTs are minted via Metaplex Token Metadata CPI.

use anchor_lang::prelude::*;
use anchor_spl::{
    token_2022::Token2022,
    token_interface::{Mint, TokenAccount, burn, Burn},
};
use mpl_token_metadata::{
    instructions::{
        CreateV1CpiBuilder,
        MintV1CpiBuilder,
    },
    types::{TokenStandard, PrintSupply},
};

declare_id!("2uk78X9roQEfCdDyiA3YEt7YjwkcVrMth8LCCcxV3smT");

// ─────────────────────────────────────────────────────────────────────────────
// Constants
// ─────────────────────────────────────────────────────────────────────────────

pub const ITEM_COUNT: usize        = 4;
pub const RESOURCE_COUNT: usize    = 6;
pub const ITEM_METADATA_SEED: &[u8] = b"item_metadata";
pub const CRAFT_AUTH_SEED: &[u8]    = b"craft_auth";

// Resource indices
pub const WOOD:     usize = 0;
pub const IRON:     usize = 1;
pub const GOLD:     usize = 2;
pub const LEATHER:  usize = 3;
pub const _STONE:   usize = 4;
pub const DIAMOND:  usize = 5;

/// Item recipes: each entry is [WOOD, IRON, GOLD, LEATHER, STONE, DIAMOND].
pub const RECIPES: [[u64; RESOURCE_COUNT]; ITEM_COUNT] = [
    // Cossack Sabre: 3×IRON + 1×WOOD + 1×LEATHER
    [1, 3, 0, 1, 0, 0],
    // Elder Staff: 2×WOOD + 1×GOLD + 1×DIAMOND
    [2, 0, 1, 0, 0, 1],
    // Kharakter Armour: 4×LEATHER + 2×IRON + 1×GOLD
    [0, 2, 1, 4, 0, 0],
    // Battle Bracelet: 4×IRON + 2×GOLD + 2×DIAMOND
    [0, 4, 2, 0, 0, 2],
];

/// Human-readable names for each item.
pub const ITEM_NAMES: [&str; ITEM_COUNT] = [
    "Cossack Sabre",
    "Elder Staff",
    "Kharakter Armour",
    "Battle Bracelet",
];

pub const ITEM_SYMBOLS: [&str; ITEM_COUNT] = ["SABRE", "STAFF", "ARMOUR", "BRACELET"];

// ─────────────────────────────────────────────────────────────────────────────
// Errors
// ─────────────────────────────────────────────────────────────────────────────

#[error_code]
pub enum CraftingError {
    #[msg("Invalid item type (must be 0-3)")]
    InvalidItemType,
    #[msg("Insufficient resources to craft this item")]
    InsufficientResources,
    #[msg("Wrong number of resource token accounts (need 6)")]
    WrongAccountCount,
}

// ─────────────────────────────────────────────────────────────────────────────
// State
// ─────────────────────────────────────────────────────────────────────────────

/// On-chain metadata for a crafted item NFT.
#[account]
#[derive(InitSpace)]
pub struct ItemMetadata {
    /// Item type index (0-3).
    pub item_type: u8,
    /// Owner wallet at time of crafting.
    pub owner: Pubkey,
    /// NFT mint address.
    pub mint: Pubkey,
    /// PDA bump.
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// Program
// ─────────────────────────────────────────────────────────────────────────────

#[program]
pub mod crafting {
    use super::*;

    /// Craft a new NFT item by burning the required resources.
    ///
    /// The instruction:
    /// 1. Validates the player has sufficient resource tokens.
    /// 2. Burns each resource via CPI to Token-2022.
    /// 3. Creates an NFT via Metaplex Token Metadata CPI.
    /// 4. Records an `ItemMetadata` PDA for the new NFT.
    ///
    /// # Arguments
    /// * `item_type` – recipe index (0=Sabre, 1=Staff, 2=Armour, 3=Bracelet).
    /// * `uri`       – IPFS / Arweave URI for the NFT metadata JSON.
    ///
    /// # Remaining accounts
    /// Must supply 6 token accounts (one per resource) in index order.
    pub fn craft_item<'info>(
        ctx: Context<'_, '_, '_, 'info, CraftItem<'info>>,
        item_type: u8,
        uri: String,
    ) -> Result<()> {
        require!(item_type < ITEM_COUNT as u8, CraftingError::InvalidItemType);

        let recipe     = RECIPES[item_type as usize];

        require!(ctx.remaining_accounts.len() >= RESOURCE_COUNT * 2, CraftingError::WrongAccountCount);

        let mint_accs: Vec<AccountInfo> = ctx.remaining_accounts[..RESOURCE_COUNT].to_vec();
        let token_accs: Vec<AccountInfo> = ctx.remaining_accounts[RESOURCE_COUNT..].to_vec();
        let player_info    = ctx.accounts.player.to_account_info();
        let token_prog_info = ctx.accounts.token_program.to_account_info();

        // ── 1. Burn required resources ──────────────────────────────────────
        for (idx, &required) in recipe.iter().enumerate() {
            if required == 0 {
                continue;
            }
            let resource_mint = mint_accs[idx].clone();
            let player_ata    = token_accs[idx].clone();

            burn(
                CpiContext::new(
                    token_prog_info.clone(),
                    Burn {
                        mint:      resource_mint,
                        from:      player_ata,
                        authority: player_info.clone(),
                    },
                ),
                required,
            )?;

            msg!("Burned {} of resource {}", required, idx);
        }

        // ── 2. Mint NFT via Metaplex ────────────────────────────────────────
        let name   = ITEM_NAMES[item_type as usize].to_string();
        let symbol = ITEM_SYMBOLS[item_type as usize].to_string();

        CreateV1CpiBuilder::new(&ctx.accounts.token_metadata_program)
            .metadata(&ctx.accounts.metadata)
            .mint(&ctx.accounts.nft_mint.to_account_info(), true)
            .authority(&ctx.accounts.player.to_account_info())
            .payer(&ctx.accounts.player.to_account_info())
            .update_authority(&ctx.accounts.player.to_account_info(), true)
            .system_program(&ctx.accounts.system_program)
            .sysvar_instructions(&ctx.accounts.sysvar_instructions)
            .spl_token_program(Some(&ctx.accounts.token_program.to_account_info()))
            .name(name)
            .symbol(symbol)
            .uri(uri)
            .seller_fee_basis_points(0)
            .token_standard(TokenStandard::NonFungible)
            .print_supply(PrintSupply::Zero)
            .invoke()?;

        MintV1CpiBuilder::new(&ctx.accounts.token_metadata_program)
            .token(&ctx.accounts.player_nft_ata.to_account_info())
            .token_owner(Some(&ctx.accounts.player.to_account_info()))
            .metadata(&ctx.accounts.metadata)
            .master_edition(Some(&ctx.accounts.master_edition))
            .mint(&ctx.accounts.nft_mint.to_account_info())
            .payer(&ctx.accounts.player.to_account_info())
            .authority(&ctx.accounts.player.to_account_info())
            .system_program(&ctx.accounts.system_program)
            .sysvar_instructions(&ctx.accounts.sysvar_instructions)
            .spl_token_program(&ctx.accounts.token_program.to_account_info())
            .spl_ata_program(&ctx.accounts.ata_program)
            .amount(1)
            .invoke()?;

        // ── 3. Record ItemMetadata PDA ──────────────────────────────────────
        let item_meta        = &mut ctx.accounts.item_metadata;
        item_meta.item_type  = item_type;
        item_meta.owner      = ctx.accounts.player.key();
        item_meta.mint       = ctx.accounts.nft_mint.key();
        item_meta.bump       = ctx.bumps.item_metadata;

        msg!(
            "Crafted {} (type {}) — mint {}",
            ITEM_NAMES[item_type as usize],
            item_type,
            ctx.accounts.nft_mint.key()
        );

        Ok(())
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Accounts
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Accounts)]
#[instruction(item_type: u8)]
pub struct CraftItem<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    /// Fresh mint for the new NFT.
    #[account(
        init,
        payer       = player,
        mint::decimals   = 0,
        mint::authority  = player,
        mint::freeze_authority = player,
    )]
    pub nft_mint: InterfaceAccount<'info, Mint>,

    /// Player's associated token account for the new NFT.
    /// CHECK: created by Metaplex MintV1 CPI.
    #[account(mut)]
    pub player_nft_ata: AccountInfo<'info>,

    /// Metaplex metadata account.
    /// CHECK: validated by Metaplex CPI.
    #[account(mut)]
    pub metadata: AccountInfo<'info>,

    /// Metaplex master edition account.
    /// CHECK: validated by Metaplex CPI.
    #[account(mut)]
    pub master_edition: AccountInfo<'info>,

    /// On-chain item metadata PDA.
    #[account(
        init,
        payer  = player,
        space  = 8 + ItemMetadata::INIT_SPACE,
        seeds  = [ITEM_METADATA_SEED, nft_mint.key().as_ref()],
        bump,
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// CHECK: Metaplex Token Metadata program.
    pub token_metadata_program: AccountInfo<'info>,

    pub token_program: Program<'info, Token2022>,

    /// CHECK: SPL Associated Token Account program.
    pub ata_program: AccountInfo<'info>,

    /// CHECK: sysvar instructions account.
    pub sysvar_instructions: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
