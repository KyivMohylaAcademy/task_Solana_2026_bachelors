use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use solana_program::keccak;
use game_shared::{
    CPI_AUTHORITY_SEED, GAME_CONFIG_SEED, PLAYER_SEED, RESOURCE_MINT_AUTH_SEED,
    GameError, ResourceType, SEARCH_COOLDOWN_SECS, SEARCH_RESOURCES_PER_CALL,
};
use resource_manager::cpi::accounts::MintResource;
use resource_manager::cpi::mint_resource;
use resource_manager::GameConfig;
use crate::state::Player;

fn enforce_cooldown(player: &mut Player, now: i64) -> Result<()> {
    let elapsed = now.saturating_sub(player.last_search_timestamp);
    require!(elapsed >= SEARCH_COOLDOWN_SECS, GameError::SearchOnCooldown);
    player.last_search_timestamp = now;
    Ok(())
}

fn roll_resources(
    slot: u64,
    timestamp: i64,
    player_key: &Pubkey,
) -> [u8; SEARCH_RESOURCES_PER_CALL as usize] {
    let mut buf = [0u8; 48];
    buf[0..8].copy_from_slice(&slot.to_le_bytes());
    buf[8..16].copy_from_slice(&timestamp.to_le_bytes());
    buf[16..48].copy_from_slice(player_key.as_ref());

    let hash = keccak::hash(&buf);
    std::array::from_fn(|i| {
        hash.0[(i * 7) % 32] % ResourceType::COUNT as u8
    })
}

/// Validates that `mint_auth` and `mint` match the expected accounts for
/// `resource_id` as registered in `game_config`.
fn validate_resource_accounts(
    mint_auth: &AccountInfo,
    mint: &AccountInfo,
    resource_id: u8,
    game_config: &GameConfig,
) -> Result<()> {
    let (expected_auth, _) = Pubkey::find_program_address(
        &[RESOURCE_MINT_AUTH_SEED, &[resource_id]],
        &resource_manager::ID,
    );
    require!(mint_auth.key() == expected_auth, GameError::InvalidResourceType);

    let resource_type = ResourceType::try_from(resource_id)?;
    require!(
        mint.key() == game_config.resource_mints[resource_type as usize],
        GameError::InvalidResourceType
    );

    Ok(())
}

pub fn handler<'info>(ctx: Context<'info, SearchResources<'info>>) -> Result<()> {
    let clock = Clock::get()?;
    enforce_cooldown(&mut ctx.accounts.player, clock.unix_timestamp)?;

    let resource_ids = roll_resources(
        clock.slot,
        clock.unix_timestamp,
        &ctx.accounts.player.owner,
    );

    let rem = ctx.remaining_accounts;
    require!(
        rem.len() == (SEARCH_RESOURCES_PER_CALL as usize) * 3,
        GameError::InvalidResourceType
    );

    let cpi_bump = ctx.bumps.cpi_authority;
    let cpi_seeds: &[&[u8]] = &[CPI_AUTHORITY_SEED, &[cpi_bump]];

    for (&resource_id, accounts) in resource_ids.iter().zip(rem.chunks(3)) {
        let [mint_auth_info, mint_info, ata_info] = match accounts {
            [a, b, c] => [a, b, c],
            _ => unreachable!()
        };

        validate_resource_accounts(
            mint_auth_info,
            mint_info,
            resource_id,
            &ctx.accounts.game_config,
        )?;

        mint_resource(
            CpiContext::new_with_signer(
                ctx.accounts.resource_manager_program.key(),
                MintResource {
                    caller_authority: ctx.accounts.cpi_authority.to_account_info(),
                    game_config:      ctx.accounts.game_config.to_account_info(),
                    mint_authority:   mint_auth_info.to_account_info(),
                    mint:             mint_info.to_account_info(),
                    recipient_ata:    ata_info.to_account_info(),
                    token_program:    ctx.accounts.token_program.to_account_info(),
                },
                &[cpi_seeds],
            ),
            resource_id,
            1,
        )?;

        let resource_type = ResourceType::try_from(resource_id)?;
        msg!("Minted 1× {}", resource_type.name());
    }

    Ok(())
}

#[derive(Accounts)]
pub struct SearchResources<'info> {
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds      = [PLAYER_SEED, owner.key().as_ref()],
        bump       = player.bump,
        constraint = player.owner == owner.key() @ GameError::NotOwner,
    )]
    pub player: Account<'info, Player>,

    #[account(
        seeds          = [GAME_CONFIG_SEED],
        bump           = game_config.bump,
        seeds::program = resource_manager::ID,
    )]
    pub game_config: Account<'info, GameConfig>,

    #[account(seeds = [CPI_AUTHORITY_SEED], bump)]
    pub cpi_authority: SystemAccount<'info>,

    pub resource_manager_program: Program<'info, resource_manager::program::ResourceManager>,
    pub token_program: Program<'info, Token2022>,
}
