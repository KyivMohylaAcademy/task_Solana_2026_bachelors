use anchor_lang::{
    prelude::*,
    solana_program::hash::hashv,
};
use anchor_spl::{
    associated_token::get_associated_token_address_with_program_id,
    token_interface::TokenInterface,
};
use game_common::{SEARCH_AUTHORITY_SEED, SEARCH_COOLDOWN_SECONDS};
use resource_manager::program::ResourceManager;
use resource_manager::{self, cpi::accounts::MintResourceViaSearch as MintResourceViaSearchAccounts};

use crate::{errors::SearchError, state::Player};

/// Accounts required to search for resources and mint them via CPI.
#[derive(Accounts)]
pub struct SearchResources<'info> {
    /// Wallet that owns the player PDA and receives the minted resources.
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        mut,
        seeds = [game_common::PLAYER_SEED, user.key().as_ref()],
        bump = player.bump
    )]
    /// Player PDA storing the owner and last successful search timestamp.
    pub player: Account<'info, Player>,
    /// Shared game config that exposes the six canonical resource mints.
    pub game_config: Account<'info, resource_manager::state::GameConfig>,
    #[account(
        seeds = [SEARCH_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: This must be the search PDA signer used for CPI mint authorization.
    pub search_authority: UncheckedAccount<'info>,
    /// CHECK: This PDA is revalidated by the resource_manager program before minting.
    pub resource_authority: UncheckedAccount<'info>,
    /// CPI handle for the resource manager program.
    pub resource_manager_program: Program<'info, ResourceManager>,
    #[account(address = anchor_spl::token_interface::spl_token_2022::ID)]
    /// Token-2022 program used by the downstream resource mint CPI.
    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler<'info>(
    ctx: Context<'_, '_, '_, 'info, SearchResources<'info>>,
) -> Result<()> {
    require_keys_eq!(
        ctx.accounts.player.owner,
        ctx.accounts.user.key(),
        SearchError::InvalidPlayerOwner
    );

    let clock = Clock::get()?;
    if ctx.accounts.player.last_search_timestamp != 0 {
        let elapsed = clock.unix_timestamp - ctx.accounts.player.last_search_timestamp;
        require!(elapsed >= SEARCH_COOLDOWN_SECONDS, SearchError::CooldownActive);
    }

    validate_remaining_accounts(
        &ctx.remaining_accounts,
        &ctx.accounts.user.key(),
        &ctx.accounts.game_config.resource_mints,
    )?;

    let entropy = hashv(&[
        &clock.slot.to_le_bytes(),
        &clock.unix_timestamp.to_le_bytes(),
        ctx.accounts.user.key().as_ref(),
    ])
    .to_bytes();
    let minted_indices = [entropy[0] % 6, entropy[1] % 6, entropy[2] % 6];

    let (_, search_bump) = Pubkey::find_program_address(&[SEARCH_AUTHORITY_SEED], &crate::ID);
    let signer_seeds: &[&[u8]] = &[SEARCH_AUTHORITY_SEED, &[search_bump]];
    let signer = [signer_seeds];

    for resource_index in minted_indices {
        let mint_account = ctx.remaining_accounts[resource_index as usize * 2].clone();
        let token_account = ctx.remaining_accounts[resource_index as usize * 2 + 1].clone();

        let cpi_accounts = MintResourceViaSearchAccounts {
            game_config: ctx.accounts.game_config.to_account_info(),
            search_authority: ctx.accounts.search_authority.to_account_info(),
            resource_authority: ctx.accounts.resource_authority.to_account_info(),
            resource_mint: mint_account,
            player_resource_account: token_account,
            token_program: ctx.accounts.token_program.to_account_info(),
        };
        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.resource_manager_program.to_account_info(),
            cpi_accounts,
            &signer,
        );
        resource_manager::cpi::mint_resource_via_search(cpi_context, resource_index, 1)?;
    }

    ctx.accounts.player.last_search_timestamp = clock.unix_timestamp;
    Ok(())
}

fn validate_remaining_accounts(
    remaining_accounts: &[AccountInfo],
    user: &Pubkey,
    resource_mints: &[Pubkey; game_common::RESOURCE_COUNT],
) -> Result<()> {
    require!(
        remaining_accounts.len() == game_common::RESOURCE_COUNT * 2,
        SearchError::InvalidRemainingAccounts
    );

    for (index, expected_mint) in resource_mints.iter().enumerate() {
        let mint_account = &remaining_accounts[index * 2];
        let token_account = &remaining_accounts[index * 2 + 1];
        require_keys_eq!(mint_account.key(), *expected_mint, SearchError::InvalidResourceMint);

        let expected_ata = get_associated_token_address_with_program_id(
            user,
            expected_mint,
            &anchor_spl::token_interface::spl_token_2022::ID,
        );
        require_keys_eq!(
            token_account.key(),
            expected_ata,
            SearchError::InvalidResourceTokenAccount
        );
    }

    Ok(())
}
