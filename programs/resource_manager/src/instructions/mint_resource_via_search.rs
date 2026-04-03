use anchor_lang::prelude::*;
use anchor_spl::token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface};
use game_common::{derive_foreign_authority, SEARCH_AUTHORITY_SEED, SEARCH_ID};

use crate::{errors::ResourceManagerError, state::GameConfig};

/// Accounts required for `search` to mint one resource to a player.
#[derive(Accounts)]
pub struct MintResourceViaSearch<'info> {
    /// Immutable game config that maps resource indices to mint addresses.
    pub game_config: Account<'info, GameConfig>,
    /// PDA signer controlled by the `search` program.
    pub search_authority: Signer<'info>,
    #[account(
        seeds = [game_common::RESOURCE_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: This PDA is the canonical authority for every resource mint.
    pub resource_authority: UncheckedAccount<'info>,
    /// The Token-2022 mint that will be increased by this CPI.
    #[account(mut)]
    pub resource_mint: InterfaceAccount<'info, Mint>,
    /// The player's Token-2022 account that receives the minted resource.
    #[account(mut)]
    pub player_resource_account: InterfaceAccount<'info, TokenAccount>,
    #[account(address = anchor_spl::token_interface::spl_token_2022::ID)]
    /// Token-2022 program that performs the mint.
    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(
    ctx: Context<MintResourceViaSearch>,
    resource_type: u8,
    amount: u64,
) -> Result<()> {
    require!(amount > 0, ResourceManagerError::InvalidAmount);
    let resource_index = resource_type as usize;
    require!(
        resource_index < game_common::RESOURCE_COUNT,
        ResourceManagerError::InvalidResourceType
    );

    let expected_search_authority = derive_foreign_authority(SEARCH_AUTHORITY_SEED, &SEARCH_ID).0;
    require_keys_eq!(
        ctx.accounts.search_authority.key(),
        expected_search_authority,
        ResourceManagerError::UnauthorizedCaller
    );
    require_keys_eq!(
        ctx.accounts.resource_mint.key(),
        ctx.accounts.game_config.resource_mints[resource_index],
        ResourceManagerError::InvalidResourceMint
    );
    require_keys_eq!(
        ctx.accounts.player_resource_account.mint,
        ctx.accounts.resource_mint.key(),
        ResourceManagerError::InvalidResourceMint
    );

    let signer_seeds: &[&[u8]] = &[game_common::RESOURCE_AUTHORITY_SEED, &[ctx.bumps.resource_authority]];
    let signer = [signer_seeds];
    let cpi_accounts = MintTo {
        mint: ctx.accounts.resource_mint.to_account_info(),
        to: ctx.accounts.player_resource_account.to_account_info(),
        authority: ctx.accounts.resource_authority.to_account_info(),
    };
    let cpi_context = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        &signer,
    );
    mint_to(cpi_context, amount)
}
