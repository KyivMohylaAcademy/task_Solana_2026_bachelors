use anchor_lang::prelude::*;
use game_shared::{PLAYER_SEED, RESOURCE_COUNT, SEARCH_COOLDOWN_SECONDS};

declare_id!("29xzFzcHVF3y1M44psCdP1Wwc4VbjVgtsDg4JkssRYVZ");

#[program]
pub mod search {
    use super::*;

    /// Creates the player PDA that tracks search cooldowns.
    pub fn initialize_player(ctx: Context<InitializePlayer>) -> Result<()> {
        let player = &mut ctx.accounts.player;
        player.owner = ctx.accounts.owner.key();
        player.last_search_timestamp = 0;
        player.bump = ctx.bumps.player;
        Ok(())
    }

    /// Performs one resource search and updates the cooldown timestamp.
    pub fn search_resources(ctx: Context<SearchResources>) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let player = &mut ctx.accounts.player;

        require_keys_eq!(
            player.owner,
            ctx.accounts.owner.key(),
            SearchError::InvalidPlayerOwner
        );

        if player.last_search_timestamp != 0 {
            let elapsed = now.saturating_sub(player.last_search_timestamp);
            require_gte!(
                elapsed,
                SEARCH_COOLDOWN_SECONDS,
                SearchError::SearchCooldownActive
            );
        }

        let resources =
            derive_resource_rolls(&ctx.accounts.owner.key(), now, player.last_search_timestamp);

        player.last_search_timestamp = now;

        emit!(SearchExecuted {
            owner: ctx.accounts.owner.key(),
            resources,
            timestamp: now,
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializePlayer<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = Player::SPACE,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump
    )]
    pub player: Account<'info, Player>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SearchResources<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump = player.bump
    )]
    pub player: Account<'info, Player>,
}

/// Stores cooldown state for a player.
#[account]
pub struct Player {
    pub owner: Pubkey,
    pub last_search_timestamp: i64,
    pub bump: u8,
}

impl Player {
    pub const SPACE: usize = 8 + 32 + 8 + 1;
}

#[event]
pub struct SearchExecuted {
    pub owner: Pubkey,
    pub resources: [u8; 3],
    pub timestamp: i64,
}

#[error_code]
pub enum SearchError {
    #[msg("The supplied player PDA does not belong to the signer.")]
    InvalidPlayerOwner,
    #[msg("Search cooldown is still active.")]
    SearchCooldownActive,
}

fn derive_resource_rolls(owner: &Pubkey, now: i64, previous_search_timestamp: i64) -> [u8; 3] {
    let owner_bytes = owner.to_bytes();

    let mut resources = [0u8; 3];
    for (index, resource) in resources.iter_mut().enumerate() {
        let entropy = (owner_bytes[index] as i64)
            .saturating_add(now)
            .saturating_add(previous_search_timestamp)
            .saturating_add(index as i64);
        *resource = entropy.rem_euclid(RESOURCE_COUNT as i64) as u8;
    }

    resources
}
