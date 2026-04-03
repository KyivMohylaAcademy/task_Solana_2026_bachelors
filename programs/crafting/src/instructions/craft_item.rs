use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::Token,
    token_interface::TokenInterface,
};
use game_common::{CRAFTING_AUTHORITY_SEED, ItemType};
use item_nft::program::ItemNft;
use item_nft::{self, cpi::accounts::MintItemViaCrafting as MintItemViaCraftingAccounts};
use resource_manager::program::ResourceManager;
use resource_manager::{self, cpi::accounts::BurnResourceViaCrafting as BurnResourceViaCraftingAccounts};
use spl_token_2022::extension::StateWithExtensions;

use crate::{errors::CraftingError, state::build_burn_plan};

/// Accounts required to burn recipe inputs and mint a crafted NFT.
#[derive(Accounts)]
pub struct CraftItem<'info> {
    /// Player crafting the item and funding any ATA allocations.
    #[account(mut)]
    pub user: Signer<'info>,
    /// Shared game config that exposes the six resource mints and item prices.
    pub game_config: Account<'info, resource_manager::state::GameConfig>,
    #[account(
        seeds = [CRAFTING_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: This must be the crafting PDA signer used for downstream CPI authorization.
    pub crafting_authority: UncheckedAccount<'info>,
    /// CPI handle for the resource manager program.
    pub resource_manager_program: Program<'info, ResourceManager>,
    /// CPI handle for the item NFT program.
    pub item_nft_program: Program<'info, ItemNft>,
    /// CHECK: This PDA is revalidated by the item_nft program before minting.
    pub item_authority: UncheckedAccount<'info>,
    /// Newly generated NFT mint keypair for the crafted item.
    #[account(mut)]
    pub item_mint: Signer<'info>,
    /// CHECK: This ATA address is validated and created by the item_nft program.
    #[account(mut)]
    pub item_token_account: UncheckedAccount<'info>,
    /// CHECK: This PDA is initialized and validated by the item_nft program.
    #[account(mut)]
    pub item_metadata: UncheckedAccount<'info>,
    /// CHECK: This PDA is validated by the item_nft program against Metaplex derivation rules.
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,
    /// CHECK: This PDA is validated by the item_nft program against Metaplex derivation rules.
    #[account(mut)]
    pub master_edition: UncheckedAccount<'info>,
    /// CHECK: This must be the canonical Metaplex metadata program.
    #[account(address = mpl_token_metadata::ID)]
    pub token_metadata_program: UncheckedAccount<'info>,
    /// SPL Token program used for NFT minting and transfer.
    pub item_token_program: Program<'info, Token>,
    #[account(address = spl_token_2022::ID)]
    /// Token-2022 program used for resource burns.
    pub resource_token_program: Interface<'info, TokenInterface>,
    /// Associated Token Program used for NFT ATA creation.
    pub associated_token_program: Program<'info, AssociatedToken>,
    /// System program used for mint/account allocations.
    pub system_program: Program<'info, System>,
    /// Rent sysvar forwarded to the item NFT program.
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler<'info>(
    ctx: Context<'_, '_, '_, 'info, CraftItem<'info>>,
    item_type: u8,
) -> Result<()> {
    let parsed_item_type =
        ItemType::try_from(item_type).map_err(|_| error!(CraftingError::InvalidItemType))?;
    let balances = validate_resource_accounts(
        &ctx.remaining_accounts,
        &ctx.accounts.user.key(),
        &ctx.accounts.game_config.resource_mints,
    )?;
    let burn_plan = build_burn_plan(parsed_item_type, balances)?;

    let (_, crafting_bump) = Pubkey::find_program_address(&[CRAFTING_AUTHORITY_SEED], &crate::ID);
    let signer_seeds: &[&[u8]] = &[CRAFTING_AUTHORITY_SEED, &[crafting_bump]];
    let signer = [signer_seeds];

    for (resource_index, amount) in burn_plan.iter().enumerate() {
        if *amount == 0 {
            continue;
        }

        let mint_account = ctx.remaining_accounts[resource_index * 2].clone();
        let token_account = ctx.remaining_accounts[resource_index * 2 + 1].clone();

        let burn_accounts = BurnResourceViaCraftingAccounts {
            user: ctx.accounts.user.to_account_info(),
            game_config: ctx.accounts.game_config.to_account_info(),
            crafting_authority: ctx.accounts.crafting_authority.to_account_info(),
            resource_mint: mint_account,
            player_resource_account: token_account,
            token_program: ctx.accounts.resource_token_program.to_account_info(),
        };
        let burn_ctx = CpiContext::new_with_signer(
            ctx.accounts.resource_manager_program.to_account_info(),
            burn_accounts,
            &signer,
        );
        resource_manager::cpi::burn_resource_via_crafting(
            burn_ctx,
            resource_index as u8,
            *amount,
        )?;
    }

    let mint_accounts = MintItemViaCraftingAccounts {
        user: ctx.accounts.user.to_account_info(),
        crafting_authority: ctx.accounts.crafting_authority.to_account_info(),
        item_authority: ctx.accounts.item_authority.to_account_info(),
        item_mint: ctx.accounts.item_mint.to_account_info(),
        item_token_account: ctx.accounts.item_token_account.to_account_info(),
        item_metadata: ctx.accounts.item_metadata.to_account_info(),
        metadata: ctx.accounts.metadata.to_account_info(),
        master_edition: ctx.accounts.master_edition.to_account_info(),
        token_metadata_program: ctx.accounts.token_metadata_program.to_account_info(),
        token_program: ctx.accounts.item_token_program.to_account_info(),
        associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
        rent: ctx.accounts.rent.to_account_info(),
    };
    let mint_ctx = CpiContext::new_with_signer(
        ctx.accounts.item_nft_program.to_account_info(),
        mint_accounts,
        &signer,
    );
    item_nft::cpi::mint_item_via_crafting(mint_ctx, item_type)
}

fn validate_resource_accounts(
    remaining_accounts: &[AccountInfo],
    user: &Pubkey,
    expected_mints: &[Pubkey; game_common::RESOURCE_COUNT],
) -> Result<[u64; game_common::RESOURCE_COUNT]> {
    require!(
        remaining_accounts.len() == game_common::RESOURCE_COUNT * 2,
        CraftingError::InvalidRemainingAccounts
    );

    let mut balances = [0u64; game_common::RESOURCE_COUNT];

    for (index, expected_mint) in expected_mints.iter().enumerate() {
        let mint_account = &remaining_accounts[index * 2];
        let token_account = &remaining_accounts[index * 2 + 1];

        require_keys_eq!(mint_account.key(), *expected_mint, CraftingError::InvalidResourceMint);

        let token_data = token_account.try_borrow_data()?;
        let token_state =
            StateWithExtensions::<spl_token_2022::state::Account>::unpack(&token_data)
                .map_err(|_| error!(CraftingError::InvalidResourceTokenAccount))?;
        require_keys_eq!(
            token_state.base.owner,
            *user,
            CraftingError::InvalidResourceTokenAccount
        );
        require_keys_eq!(
            token_state.base.mint,
            *expected_mint,
            CraftingError::InvalidResourceTokenAccount
        );
        balances[index] = token_state.base.amount;
    }

    Ok(balances)
}
