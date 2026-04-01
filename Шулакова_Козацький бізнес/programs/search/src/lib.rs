use anchor_lang::prelude::*;
use anchor_spl::token_interface::TokenInterface;

declare_id!("9n7vWXyeeTH8Qv4zC6mFFhEeGjwbG1LKDV5ni5H6tEEp");

/// PDA seed for player timer account.
pub const PLAYER_SEED: &[u8] = b"player";
/// PDA seed used by search when minting resources via CPI.
pub const SEARCH_AUTHORITY_SEED: &[u8] = b"search-authority";
/// Search cooldown in production builds.
#[cfg(not(feature = "testing"))]
pub const SEARCH_COOLDOWN_SECONDS: i64 = 60;
/// Shortened search cooldown for local testing builds.
#[cfg(feature = "testing")]
pub const SEARCH_COOLDOWN_SECONDS: i64 = 2;

#[program]
pub mod search {
    use super::*;

    /// Creates player account for search cooldown tracking.
    pub fn init_player(ctx: Context<InitPlayer>) -> Result<()> {
        let player = &mut ctx.accounts.player;
        player.owner = ctx.accounts.owner.key();
        player.last_search_timestamp = 0;
        player.bump = ctx.bumps.player;
        Ok(())
    }

    /// Finds three pseudo-random resources once per 60 seconds.
    pub fn search_resources<'info>(
        ctx: Context<'_, '_, '_, 'info, SearchResources<'info>>,
    ) -> Result<()> {
        require_keys_eq!(
            ctx.accounts.player.owner,
            ctx.accounts.owner.key(),
            SearchError::InvalidOwner
        );

        let clock = Clock::get()?;
        let now = clock.unix_timestamp;
        let last = ctx.accounts.player.last_search_timestamp;
        require!(
            last == 0 || now.saturating_sub(last) >= SEARCH_COOLDOWN_SECONDS,
            SearchError::SearchCooldownActive
        );

        let mut generated = [0u8; 3];
        let mut amounts = [0u64; 6];
        let owner_bytes = ctx.accounts.owner.key().to_bytes();
        let mut seed = [0u8; 8];
        seed.copy_from_slice(&owner_bytes[..8]);
        let mut entropy = u64::from_le_bytes(seed) ^ clock.slot ^ (now as u64);

        for i in 0..3 {
            entropy = entropy
                .rotate_left(13)
                .wrapping_mul(1_103_515_245)
                .wrapping_add((i as u64) + 12_345);
            let resource_id = (entropy % 6) as u8;
            generated[i] = resource_id;
            amounts[resource_id as usize] += 1;
        }

        let cpi_accounts = resource_manager::cpi::accounts::MintResources {
            game_config: ctx.accounts.game_config.to_account_info(),
            owner: ctx.accounts.owner.to_account_info(),
            caller_authority: ctx.accounts.search_authority.to_account_info(),
            resource_authority: ctx.accounts.resource_authority.to_account_info(),
            token_program: ctx.accounts.token_program.to_account_info(),
        };

        let bump = ctx.bumps.search_authority;
        let signer_seeds: &[&[&[u8]]] = &[&[SEARCH_AUTHORITY_SEED, &[bump]]];
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.resource_manager_program.to_account_info(),
            cpi_accounts,
            signer_seeds,
        )
        .with_remaining_accounts(ctx.remaining_accounts.to_vec());
        resource_manager::cpi::mint_resources(cpi_ctx, amounts)?;

        ctx.accounts.player.last_search_timestamp = now;
        emit!(SearchExecuted {
            owner: ctx.accounts.owner.key(),
            resources: generated,
            timestamp: now,
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitPlayer<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Player::LEN,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump
    )]
    pub player: Account<'info, Player>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SearchResources<'info> {
    #[account(
        mut,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump = player.bump,
        has_one = owner
    )]
    pub player: Account<'info, Player>,
    #[account(mut)]
    pub owner: Signer<'info>,
    /// CHECK: PDA signer used for `resource_manager` caller checks.
    #[account(seeds = [SEARCH_AUTHORITY_SEED], bump)]
    pub search_authority: UncheckedAccount<'info>,
    /// CHECK: PDA signer for token mint authority in `resource_manager`.
    #[account(
        seeds = [resource_manager::RESOURCE_AUTHORITY_SEED],
        bump,
        seeds::program = resource_manager::ID
    )]
    pub resource_authority: UncheckedAccount<'info>,
    pub game_config: Account<'info, resource_manager::GameConfig>,
    pub token_program: Interface<'info, TokenInterface>,
    pub resource_manager_program: Program<'info, resource_manager::program::ResourceManager>,
}

/// Player state used for 60-second resource search cooldown.
#[account]
pub struct Player {
    pub owner: Pubkey,
    pub last_search_timestamp: i64,
    pub bump: u8,
}

impl Player {
    pub const LEN: usize = 32 + 8 + 1;
}

#[event]
pub struct SearchExecuted {
    pub owner: Pubkey,
    pub resources: [u8; 3],
    pub timestamp: i64,
}

#[error_code]
pub enum SearchError {
    #[msg("Player owner mismatch")]
    InvalidOwner,
    #[msg("Search cooldown is still active")]
    SearchCooldownActive,
}
