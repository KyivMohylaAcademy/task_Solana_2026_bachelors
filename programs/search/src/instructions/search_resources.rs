//! Instruction: Search for resources with a 60-second on-chain cooldown.
//!
//! ## Flow
//! 1. Read the current on-chain time via `Clock::get()`.
//! 2. Check the 60-second cooldown: if `elapsed < 60` and it's not the first search,
//!    return `CooldownNotExpired` error.
//! 3. Generate pseudo-random resource indices using SHA-256 hash of
//!    `(unix_timestamp, slot, player_owner_pubkey)`.
//! 4. Mint 1 token of each resource via CPI to `resource_manager::mint_resource`.
//!    The resource mints and player ATAs are passed in `remaining_accounts` as
//!    3 pairs of `[mint, ATA]`.
//! 5. Update `Player.last_search_timestamp` to the current time.
//! 6. Emit a `SearchCompleted` event with the discovered resource indices.
//!
//! ## Security
//! - `owner: Signer` ensures the player signs the transaction.
//! - `constraint = player.owner == owner.key()` prevents impersonation.
//! - Cooldown is enforced on-chain via the PDA timestamp.

use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use resource_manager::cpi::accounts::MintResource;
use resource_manager::program::ResourceManager;
use resource_manager::{self, ResourceAuthority, RESOURCE_AUTHORITY_SEED};

use crate::{
    constants::{PLAYER_SEED, SEARCH_COOLDOWN, RESOURCES_PER_SEARCH, RESOURCE_TYPE_COUNT},
    errors::SearchError,
    events::SearchCompleted,
    state::Player,
};

/// Handler: enforces cooldown, generates random resources, mints via CPI, updates timestamp.
pub fn search_resources_handler<'info>(
    ctx: Context<'_, '_, 'info, 'info, SearchResources<'info>>,
) -> Result<()> {
    let clock = Clock::get()?;
    let player = &mut ctx.accounts.player;

    // === 60-SECOND ON-CHAIN COOLDOWN CHECK ===
    // Calculate time elapsed since the player's last search.
    // If last_search_timestamp == 0 (first search ever), skip the cooldown.
    let elapsed = clock.unix_timestamp - player.last_search_timestamp;
    require!(
        elapsed >= SEARCH_COOLDOWN || player.last_search_timestamp == 0,
        SearchError::CooldownNotExpired
    );

    // === PSEUDO-RANDOM RESOURCE GENERATION ===
    // Hash (timestamp + slot + player_pubkey) to get deterministic-but-unpredictable bytes.
    // Not cryptographically secure randomness, but sufficient for a game.
    let seed_data = [
        clock.unix_timestamp.to_le_bytes().as_ref(),
        clock.slot.to_le_bytes().as_ref(),
        player.owner.as_ref(),
    ]
    .concat();
    let hash = solana_sha256_hasher::hash(&seed_data);

    // Take the first 3 bytes of the hash, mod 6, to get 3 resource type indices (0–5)
    let resource_indices: [u8; 3] = [
        hash.to_bytes()[0] % RESOURCE_TYPE_COUNT,
        hash.to_bytes()[1] % RESOURCE_TYPE_COUNT,
        hash.to_bytes()[2] % RESOURCE_TYPE_COUNT,
    ];

    // === MINT RESOURCES VIA CPI ===
    // remaining_accounts must contain exactly 6 accounts: 3 pairs of [mint, player_ATA]
    let remaining = &ctx.remaining_accounts;
    require!(
        remaining.len() == RESOURCES_PER_SEARCH as usize * 2,
        SearchError::InvalidRemainingAccounts
    );

    // For each pair, call resource_manager::mint_resource to mint 1 token
    for i in 0..RESOURCES_PER_SEARCH as usize {
        let mint_info = remaining[i * 2].clone();
        let ata_info = remaining[i * 2 + 1].clone();

        let cpi_accounts = MintResource {
            resource_authority: ctx.accounts.resource_authority.to_account_info(),
            mint: mint_info,
            player_token_account: ata_info,
            token_program: ctx.accounts.token_program.to_account_info(),
        };
        let cpi_program = ctx.accounts.resource_manager_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        resource_manager::cpi::mint_resource(cpi_ctx, 1)?;
    }

    // === UPDATE COOLDOWN TIMESTAMP ===
    // Record the current time so the next search must wait at least 60 seconds
    player.last_search_timestamp = clock.unix_timestamp;

    // Emit event for off-chain indexing
    emit!(SearchCompleted {
        player: player.owner,
        resources: resource_indices,
        timestamp: clock.unix_timestamp,
    });

    Ok(())
}

/// Accounts required by `search_resources`.
///
/// Additionally requires `remaining_accounts`: 3 pairs of `[resource_mint, player_ATA]`
/// (6 AccountInfo total) for the CPI mint calls.
#[derive(Accounts)]
pub struct SearchResources<'info> {
    /// Player PDA — stores cooldown timestamp. Seeds: `["player", owner]`.
    /// `constraint` ensures the signer (`owner`) matches the PDA's recorded owner,
    /// preventing one player from searching with another's account.
    #[account(
        mut,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump = player.bump,
        constraint = player.owner == owner.key() @ SearchError::Unauthorized,
    )]
    pub player: Account<'info, Player>,

    /// The player performing the search — must be a `Signer` (owner check).
    /// This is the key requirement: all transactions are signed by the user.
    #[account(mut)]
    pub owner: Signer<'info>,

    /// ResourceAuthority PDA from the resource_manager program.
    /// Verified via cross-program seed derivation (`seeds::program`).
    /// Passed to the CPI as the mint authority.
    #[account(
        seeds = [RESOURCE_AUTHORITY_SEED],
        bump = resource_authority.bump,
        seeds::program = resource_manager_program.key(),
    )]
    pub resource_authority: Account<'info, ResourceAuthority>,

    /// The resource_manager program — target of the CPI calls.
    pub resource_manager_program: Program<'info, ResourceManager>,
    /// Token-2022 program — passed through to the CPI.
    pub token_program: Program<'info, Token2022>,
}
