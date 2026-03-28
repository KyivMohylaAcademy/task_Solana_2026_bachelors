//! # Search Program
//!
//! Allows players to search for resources once every 60 seconds.
//! Each search awards 3 random resource tokens (SPL Token-2022).
//! Randomness is derived from a combination of the slot hash and
//! the player's last-search timestamp — sufficient for a casual game.
//!
//! The cooldown is enforced on-chain via a `PlayerState` PDA that
//! records the unix timestamp of the last successful search.

use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{Mint, TokenAccount};

declare_id!("GsTsa2bguXRYnEioRy3ivBsiQTT3GG7XgEnT1E8uh8R1");

pub const SEARCH_COOLDOWN_SECS: i64 = 60;
pub const RESOURCES_PER_SEARCH: usize = 3;
pub const RESOURCE_COUNT: usize = 6;
pub const PLAYER_STATE_SEED: &[u8] = b"player_state";

#[error_code]
pub enum SearchError {
    #[msg("Search cooldown has not elapsed — wait 60 seconds")]
    CooldownNotElapsed,
    #[msg("Clock is unavailable")]
    ClockUnavailable,
    #[msg("Insufficient remaining accounts (need 12: 6 mints + 6 token accounts)")]
    InsufficientTokenAccounts,
}

#[account]
#[derive(InitSpace)]
pub struct PlayerState {
    pub owner: Pubkey,
    pub last_search_timestamp: i64,
    pub bump: u8,
}

#[program]
pub mod search {
    use super::*;

    pub fn register_player(ctx: Context<RegisterPlayer>) -> Result<()> {
        let state       = &mut ctx.accounts.player_state;
        state.owner     = ctx.accounts.player.key();
        state.last_search_timestamp = 0;
        state.bump      = ctx.bumps.player_state;
        msg!("Player {} registered", state.owner);
        Ok(())
    }

    /// Search for resources.
    ///
    /// # Remaining accounts (12 total)
    /// 0-5:  resource mint accounts (in index order)
    /// 6-11: player token accounts for each resource (in index order)
    pub fn search_resources<'info>(
        ctx: Context<'_, '_, 'info, 'info, SearchResources<'info>>,
    ) -> Result<()> {
        let clock = Clock::get()?;
        let now   = clock.unix_timestamp;

        let state = &mut ctx.accounts.player_state;
        require!(
            state.owner == ctx.accounts.player.key(),
            SearchError::CooldownNotElapsed
        );
        require!(
            now - state.last_search_timestamp >= SEARCH_COOLDOWN_SECS,
            SearchError::CooldownNotElapsed
        );

        require!(
            ctx.remaining_accounts.len() >= RESOURCE_COUNT * 2,
            SearchError::InsufficientTokenAccounts
        );

        let mints      = &ctx.remaining_accounts[..RESOURCE_COUNT];
        let token_accs = &ctx.remaining_accounts[RESOURCE_COUNT..];

        // Lightweight pseudo-random index selection.
        let seed = (now as u64)
            .wrapping_mul(6364136223846793005)
            .wrapping_add(clock.slot);

        for i in 0..RESOURCES_PER_SEARCH {
            let shift = (i as u64) * 13;
            let idx   = ((seed >> shift) % RESOURCE_COUNT as u64) as usize;

            let mint_info = mints[idx].clone();
            let dest_info = token_accs[idx].clone();

            msg!(
                "Search: awarding 1 unit of resource {} to {}",
                idx,
                dest_info.key()
            );

            resource_manager_cpi::cpi_mint_resource(
                ctx.accounts.resource_manager_program.key(),
                &ctx.accounts.mint_authority,
                &mint_info,
                &dest_info,
                &ctx.accounts.token_program.to_account_info(),
                idx as u8,
                1,
            )?;
        }

        state.last_search_timestamp = now;
        msg!("Search completed at {}", now);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct RegisterPlayer<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        init,
        payer  = player,
        space  = 8 + PlayerState::INIT_SPACE,
        seeds  = [PLAYER_STATE_SEED, player.key().as_ref()],
        bump,
    )]
    pub player_state: Account<'info, PlayerState>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SearchResources<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        mut,
        seeds  = [PLAYER_STATE_SEED, player.key().as_ref()],
        bump   = player_state.bump,
    )]
    pub player_state: Account<'info, PlayerState>,

    /// CHECK: PDA mint authority of resource_manager — validated there.
    pub mint_authority: AccountInfo<'info>,

    /// CHECK: resource_manager program ID.
    pub resource_manager_program: AccountInfo<'info>,

    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}

mod resource_manager_cpi {
    use anchor_lang::{prelude::*, solana_program::instruction::Instruction};

    #[allow(clippy::too_many_arguments)]
    pub fn cpi_mint_resource<'info>(
        program_id: Pubkey,
        mint_authority: &AccountInfo<'info>,
        mint: &AccountInfo<'info>,
        destination: &AccountInfo<'info>,
        token_program: &AccountInfo<'info>,
        resource_index: u8,
        amount: u64,
    ) -> Result<()> {
        // Anchor discriminator for `cpi_mint_resource`
        // sha256("global:cpi_mint_resource")[0..8]
        let discriminator: [u8; 8] = [0xe4, 0x3a, 0x1c, 0x7b, 0x22, 0x5f, 0x8d, 0x11];

        let mut data = discriminator.to_vec();
        data.push(resource_index);
        data.extend_from_slice(&amount.to_le_bytes());

        let accounts = vec![
            AccountMeta::new_readonly(mint_authority.key(), false),
            AccountMeta::new(mint.key(), false),
            AccountMeta::new(destination.key(), false),
            AccountMeta::new_readonly(*token_program.key, false),
        ];

        let ix = Instruction { program_id, accounts, data };

        anchor_lang::solana_program::program::invoke_signed(
            &ix,
            &[
                mint_authority.clone(),
                mint.clone(),
                destination.clone(),
                token_program.clone(),
            ],
            &[],
        )?;

        Ok(())
    }
}
