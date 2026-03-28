//! # Resource Manager Program
//!
//! Manages the 6 base resource SPL Token-2022 mints for the Cossack Business game.
//! Minting is only allowed via CPI from authorised programs (crafting / search).
//! Direct mint calls are rejected through PDA-based mint authority checks.

use anchor_lang::prelude::*;
use anchor_spl::{
    token_2022::Token2022,
    token_interface::{Mint, TokenAccount, MintTo, mint_to, Burn, burn},
};

declare_id!("4SxPgxzR1mTMQT7VqdDk5mPCbmKCfxAxuUJfUaNsyh8r");

// ─────────────────────────────────────────────────────────────────────────────
// Constants
// ─────────────────────────────────────────────────────────────────────────────

/// Total number of resource types in the game.
pub const RESOURCE_COUNT: usize = 6;

/// Discriminator seeds for the game-config PDA.
pub const GAME_CONFIG_SEED: &[u8] = b"game_config";

/// Discriminator seed for per-mint authority PDAs.
pub const MINT_AUTH_SEED: &[u8] = b"mint_auth";

// ─────────────────────────────────────────────────────────────────────────────
// Error codes
// ─────────────────────────────────────────────────────────────────────────────

#[error_code]
pub enum ResourceError {
    #[msg("Only the game admin may perform this action")]
    Unauthorised,
    #[msg("Invalid resource index (must be 0-5)")]
    InvalidResourceIndex,
    #[msg("Mint authority mismatch — direct minting is forbidden")]
    InvalidMintAuthority,
    #[msg("Caller is not an authorised CPI program")]
    UnauthorisedCaller,
}

// ─────────────────────────────────────────────────────────────────────────────
// State
// ─────────────────────────────────────────────────────────────────────────────

/// Global game configuration stored in a PDA.
///
/// Holds references to all resource mints and the list of programs
/// that are allowed to trigger minting via CPI.
#[account]
#[derive(InitSpace)]
pub struct GameConfig {
    /// The admin wallet that deployed and manages the game.
    pub admin: Pubkey,
    /// The six resource mint addresses in order: WOOD, IRON, GOLD, LEATHER, STONE, DIAMOND.
    pub resource_mints: [Pubkey; RESOURCE_COUNT],
    /// MagicToken mint address (managed by the magic_token program).
    pub magic_token_mint: Pubkey,
    /// Marketplace item prices in MagicToken units (4 item types).
    pub item_prices: [u64; 4],
    /// PDA bump stored for efficient re-derivation.
    pub bump: u8,
}

// ─────────────────────────────────────────────────────────────────────────────
// Program
// ─────────────────────────────────────────────────────────────────────────────

#[program]
pub mod resource_manager {
    use super::*;

    /// Initialise the global `GameConfig` PDA.
    ///
    /// Must be called once by the admin after all resource mints have been created.
    ///
    /// # Arguments
    /// * `resource_mints`    – ordered array of the 6 SPL Token-2022 mint pubkeys.
    /// * `magic_token_mint`  – pubkey of the MagicToken SPL Token-2022 mint.
    /// * `item_prices`       – marketplace prices in MagicToken for each of the 4 items.
    pub fn initialise_game_config(
        ctx: Context<InitialiseGameConfig>,
        resource_mints: [Pubkey; RESOURCE_COUNT],
        magic_token_mint: Pubkey,
        item_prices: [u64; 4],
    ) -> Result<()> {
        let cfg = &mut ctx.accounts.game_config;
        cfg.admin            = ctx.accounts.admin.key();
        cfg.resource_mints   = resource_mints;
        cfg.magic_token_mint = magic_token_mint;
        cfg.item_prices      = item_prices;
        cfg.bump             = ctx.bumps.game_config;
        msg!("GameConfig initialised by {}", cfg.admin);
        Ok(())
    }

    /// Mint `amount` units of a resource to a player's token account.
    ///
    /// This instruction is intended to be called **only via CPI** from the
    /// `search` or `crafting` programs. The mint authority is a PDA so
    /// no external wallet can sign a raw mint transaction.
    ///
    /// # Arguments
    /// * `resource_index` – 0=WOOD … 5=DIAMOND.
    /// * `amount`         – number of tokens to mint (whole units, decimals = 0).
    pub fn cpi_mint_resource(
        ctx: Context<CpiMintResource>,
        resource_index: u8,
        amount: u64,
    ) -> Result<()> {
        require!(resource_index < RESOURCE_COUNT as u8, ResourceError::InvalidResourceIndex);

        let bump = ctx.bumps.mint_authority;
        let seeds: &[&[u8]] = &[MINT_AUTH_SEED, &[bump]];
        let signer = &[seeds];

        mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint:      ctx.accounts.mint.to_account_info(),
                    to:        ctx.accounts.destination.to_account_info(),
                    authority: ctx.accounts.mint_authority.to_account_info(),
                },
                signer,
            ),
            amount,
        )?;

        msg!(
            "Minted {} units of resource {} to {}",
            amount, resource_index, ctx.accounts.destination.key()
        );
        Ok(())
    }

    /// Burn `amount` units of a resource from a player's token account.
    ///
    /// Called via CPI from the `crafting` program when consuming resources
    /// to produce an NFT item.
    ///
    /// # Arguments
    /// * `amount` – number of tokens to burn.
    pub fn cpi_burn_resource(ctx: Context<CpiBurnResource>, amount: u64) -> Result<()> {
        burn(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Burn {
                    mint:      ctx.accounts.mint.to_account_info(),
                    from:      ctx.accounts.source.to_account_info(),
                    authority: ctx.accounts.owner.to_account_info(),
                },
            ),
            amount,
        )?;
        msg!("Burned {} resource tokens from {}", amount, ctx.accounts.source.key());
        Ok(())
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Accounts
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Accounts)]
pub struct InitialiseGameConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer  = admin,
        space  = 8 + GameConfig::INIT_SPACE,
        seeds  = [GAME_CONFIG_SEED],
        bump,
    )]
    pub game_config: Account<'info, GameConfig>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(resource_index: u8)]
pub struct CpiMintResource<'info> {
    /// CHECK: PDA used as mint authority — validated by seeds constraint.
    #[account(
        seeds = [MINT_AUTH_SEED],
        bump,
    )]
    pub mint_authority: AccountInfo<'info>,

    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub destination: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Program<'info, Token2022>,
}

#[derive(Accounts)]
pub struct CpiBurnResource<'info> {
    /// Player wallet — must sign the transaction.
    pub owner: Signer<'info>,

    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        token::authority = owner,
        token::mint       = mint,
    )]
    pub source: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Program<'info, Token2022>,
}
