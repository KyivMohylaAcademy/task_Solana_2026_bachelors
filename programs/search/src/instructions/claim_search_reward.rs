use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};
use resource_manager::cpi::accounts::MintResourceBySearch;
use resource_manager::program::ResourceManager;
use resource_manager::state::GameConfig;
use crate::constants::seeds::{PLAYER_SEED, SEARCH_AUTHORITY_SEED};
use crate::errors::SearchError;
use crate::state::Player;
pub fn claim_search_reward_handler(
    ctx: Context<ClaimSearchReward>,
    reward_index: u8,
) -> Result<()> {
    let player = &mut ctx.accounts.player;

    require!(player.pending_rewards, SearchError::NoPendingRewards);
    require!(reward_index < 3, SearchError::InvalidRewardIndex);

    let bit = 1u8 << reward_index;
    require!(player.claim_mask & bit != 0, SearchError::RewardAlreadyClaimed);

    let roll = player.last_rolls[reward_index as usize];

    let cpi_accounts = MintResourceBySearch {
        game_config: ctx.accounts.game_config.to_account_info(),
        search_authority: ctx.accounts.search_authority.to_account_info(),
        search_program: ctx.accounts.search_program.to_account_info(),
        resource_authority: ctx.accounts.resource_authority.to_account_info(),
        resource_mint: ctx.accounts.resource_mint.to_account_info(),
        owner_resource_ata: ctx.accounts.owner_resource_ata.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
    };
    let authority_bump = ctx.bumps.search_authority;
    let signer_seeds: &[&[u8]] = &[SEARCH_AUTHORITY_SEED, &[authority_bump]];
    let signer = &[signer_seeds];
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.resource_manager_program.to_account_info(),
        cpi_accounts,
        signer,
    );

    resource_manager::cpi::mint_resource_by_search(cpi_ctx, roll, 1)?;

    player.claim_mask &= !bit;
    if player.claim_mask == 0 {
        player.pending_rewards = false;
    }

    Ok(())
}

#[derive(Accounts)]
pub struct ClaimSearchReward<'info> {
    #[account(
        mut,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump = player.bump,
        has_one = owner
    )]
    pub player: Account<'info, Player>,

    #[account(mut)]
    pub owner: Signer<'info>,
    /// CHECK: PDA signer for search program, validated by seeds constraint
    #[account(
        seeds = [SEARCH_AUTHORITY_SEED],
        bump
    )]
    pub search_authority: UncheckedAccount<'info>,
    /// CHECK: validated by fixed address constraint against this program id
    #[account(address = crate::ID)]
    pub search_program: UncheckedAccount<'info>,

    #[account(
        seeds = [b"game_config"],
        bump = game_config.bump,
        seeds::program = resource_manager_program.key()
    )]
    pub game_config: Account<'info, GameConfig>,

    /// CHECK: PDA mint authority in resource_manager, validated there
    #[account(
        seeds = [b"resource_authority"],
        bump,
        seeds::program = resource_manager_program.key()
    )]
    pub resource_authority: UncheckedAccount<'info>,
    pub resource_manager_program: Program<'info, ResourceManager>,
    #[account(mut)]
    pub resource_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub owner_resource_ata: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}