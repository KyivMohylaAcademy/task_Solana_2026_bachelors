use anchor_lang::prelude::*;
use anchor_spl::token_interface::TokenInterface;
use game_shared::{PLAYER_SEED, RESOURCE_COUNT, SEARCH_COOLDOWN_SECONDS};
use resource_manager::program::ResourceManager;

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
    pub fn search_resources<'info>(
        ctx: Context<'_, '_, '_, 'info, SearchResources<'info>>,
    ) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let previous_search_timestamp = ctx.accounts.player.last_search_timestamp;

        require_keys_eq!(
            ctx.accounts.player.owner,
            ctx.accounts.owner.key(),
            SearchError::InvalidPlayerOwner
        );

        if previous_search_timestamp != 0 {
            let elapsed = now.saturating_sub(previous_search_timestamp);
            require_gte!(
                elapsed,
                SEARCH_COOLDOWN_SECONDS,
                SearchError::SearchCooldownActive
            );
        }

        let resources =
            derive_resource_rolls(&ctx.accounts.owner.key(), now, previous_search_timestamp);

        for resource in resources {
            mint_resource_for_search(&ctx, resource)?;
        }

        ctx.accounts.player.last_search_timestamp = now;

        emit!(SearchExecuted {
            owner: ctx.accounts.owner.key(),
            resources,
            timestamp: now,
        });

        Ok(())
    }
}

/// Accounts required to create a player's cooldown PDA.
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

/// Accounts required to perform one search and mint found resources.
#[derive(Accounts)]
pub struct SearchResources<'info> {
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump = player.bump
    )]
    pub player: Account<'info, Player>,
    pub game_config: Account<'info, resource_manager::GameConfig>,
    pub resource_manager_program: Program<'info, ResourceManager>,
    pub token_program: Interface<'info, TokenInterface>,
}

/// Stores cooldown state for a player.
#[account]
pub struct Player {
    pub owner: Pubkey,
    pub last_search_timestamp: i64,
    pub bump: u8,
}

impl Player {
    /// Serialized account size including the Anchor discriminator.
    pub const SPACE: usize = 8 + 32 + 8 + 1;
}

/// Event emitted after a successful search.
#[event]
pub struct SearchExecuted {
    pub owner: Pubkey,
    pub resources: [u8; 3],
    pub timestamp: i64,
}

/// Errors returned by the search program.
#[error_code]
pub enum SearchError {
    #[msg("The supplied player PDA does not belong to the signer.")]
    InvalidPlayerOwner,
    #[msg("Search cooldown is still active.")]
    SearchCooldownActive,
    #[msg("A rolled resource id was outside the supported range.")]
    InvalidRolledResource,
    #[msg("Search requires six resource mints followed by six token accounts.")]
    MissingSearchAccounts,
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

fn mint_resource_for_search<'info>(
    ctx: &Context<'_, '_, '_, 'info, SearchResources<'info>>,
    resource_kind: u8,
) -> Result<()> {
    require!(
        ctx.remaining_accounts.len() >= RESOURCE_COUNT * 2,
        SearchError::MissingSearchAccounts
    );
    let resource_index = resource_kind as usize;
    require!(
        resource_index < RESOURCE_COUNT,
        SearchError::InvalidRolledResource
    );

    let resource_mint = ctx.remaining_accounts[resource_index].clone();
    let recipient_token_account = ctx.remaining_accounts[RESOURCE_COUNT + resource_index].clone();

    let owner_key = ctx.accounts.owner.key();
    let player_bump = ctx.accounts.player.bump;
    let signer_seeds: &[&[u8]] = &[PLAYER_SEED, owner_key.as_ref(), &[player_bump]];
    let cpi_accounts = resource_manager::cpi::accounts::MintResource {
        caller_authority: ctx.accounts.player.to_account_info(),
        game_config: ctx.accounts.game_config.to_account_info(),
        owner: ctx.accounts.owner.to_account_info(),
        resource_mint,
        recipient_token_account,
        token_program: ctx.accounts.token_program.to_account_info(),
    };
    let signer = [signer_seeds];

    resource_manager::cpi::mint_resource(
        CpiContext::new_with_signer(
            ctx.accounts.resource_manager_program.to_account_info(),
            cpi_accounts,
            &signer,
        ),
        resource_kind,
        1,
    )
}
