use anchor_lang::prelude::*;
use anchor_spl::token_interface::TokenInterface;

use resource_manager::cpi::accounts::MintResources;
use resource_manager::program::ResourceManager;

use crate::constants::{PLAYER_SEED, SEARCH_AUTHORITY_SEED, SEARCH_COOLDOWN_SECONDS};
use crate::errors::SearchError;
use crate::events::SearchEvent;
use crate::state::PlayerState;

pub fn handler<'info>(
    ctx: Context<'_, '_, '_, 'info, SearchResources<'info>>,
) -> Result<()> {
    // ===== Validate owner =====
    require_keys_eq!(
        ctx.accounts.player_state.owner,
        ctx.accounts.owner.key(),
        SearchError::InvalidOwner
    );

    // ===== Enforce cooldown =====
    let clock = Clock::get()?;
    let now_ts = clock.unix_timestamp;
    let last_ts = ctx.accounts.player_state.last_search_timestamp;

    require!(
        last_ts == 0 || now_ts.saturating_sub(last_ts) >= SEARCH_COOLDOWN_SECONDS,
        SearchError::SearchCooldownActive
    );

    // ===== Generate pseudo-random resource IDs =====
    let mut generated_ids = [0u8; 3];
    let mut mint_plan = [0u64; 6];

    let owner_bytes = ctx.accounts.owner.key().to_bytes();
    let mut seed_bytes = [0u8; 8];
    seed_bytes.copy_from_slice(&owner_bytes[..8]);

    let mut entropy = u64::from_le_bytes(seed_bytes)
        ^ clock.slot
        ^ (now_ts as u64);

    for i in 0..3 {
        entropy = entropy
            .rotate_left(13)
            .wrapping_mul(1_103_515_245)
            .wrapping_add((i as u64) + 12_345);

        let res_id = (entropy % 6) as u8;

        generated_ids[i] = res_id;
        mint_plan[res_id as usize] += 1;
    }

    // ===== CPI into resource_manager =====
    let cpi_accounts = MintResources {
        game_config: ctx.accounts.game_config.to_account_info(),
        owner: ctx.accounts.owner.to_account_info(),
        caller_authority: ctx.accounts.search_authority.to_account_info(),
        resource_authority: ctx.accounts.resource_authority.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
    };

    let bump = ctx.bumps.search_authority;

    let signer_seeds: &[&[&[u8]]] = &[
        &[SEARCH_AUTHORITY_SEED, &[bump]],
    ];

    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.resource_manager_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    )
    .with_remaining_accounts(ctx.remaining_accounts.to_vec());

    resource_manager::cpi::distribute_resources(cpi_ctx, mint_plan)?;

    // ===== Update state =====
    ctx.accounts.player_state.last_search_timestamp = now_ts;

    // ===== Emit event =====
    emit!(SearchEvent {
        user: ctx.accounts.owner.key(),
        found_resources: generated_ids,
        timestamp: now_ts,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct SearchResources<'info> {
    #[account(
        mut,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump = player_state.bump,
        has_one = owner
    )]
    pub player_state: Account<'info, PlayerState>,

    #[account(mut)]
    pub owner: Signer<'info>,

    /// CHECK: authority PDA for CPI access control
    #[account(
        seeds = [SEARCH_AUTHORITY_SEED],
        bump
    )]
    pub search_authority: UncheckedAccount<'info>,

    /// CHECK: must match resource_manager authority
    #[account(
        seeds = [resource_manager::constants::RESOURCE_AUTH_SEED],
        bump,
        seeds::program = resource_manager::ID
    )]
    pub resource_authority: UncheckedAccount<'info>,

    pub game_config: Account<'info, resource_manager::state::GameConfig>,

    pub token_program: Interface<'info, TokenInterface>,

    pub resource_manager_program: Program<'info, ResourceManager>,
}