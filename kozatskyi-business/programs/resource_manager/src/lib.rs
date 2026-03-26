use anchor_lang::prelude::*;
use game_shared::{GAME_CONFIG_SEED, ITEM_COUNT, RESOURCE_COUNT};

declare_id!("2kwm1SqyZQqLyhnV6e9aFjBuf2xHorfWwKeszfq3Q2W5");

#[program]
pub mod resource_manager {
    use super::*;

    /// Initializes the global game configuration PDA.
    pub fn initialize_game(
        ctx: Context<InitializeGame>,
        item_prices: [u64; ITEM_COUNT],
    ) -> Result<()> {
        let game_config = &mut ctx.accounts.game_config;
        game_config.admin = ctx.accounts.admin.key();
        game_config.resource_mints = [Pubkey::default(); RESOURCE_COUNT];
        game_config.magic_token_mint = Pubkey::default();
        game_config.item_prices = item_prices;
        game_config.bump = ctx.bumps.game_config;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeGame<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = GameConfig::SPACE,
        seeds = [GAME_CONFIG_SEED],
        bump
    )]
    pub game_config: Account<'info, GameConfig>,
    pub system_program: Program<'info, System>,
}

/// Stores the immutable game-wide configuration and admin authority.
#[account]
pub struct GameConfig {
    pub admin: Pubkey,
    pub resource_mints: [Pubkey; RESOURCE_COUNT],
    pub magic_token_mint: Pubkey,
    pub item_prices: [u64; ITEM_COUNT],
    pub bump: u8,
}

impl GameConfig {
    pub const SPACE: usize = 8 + 32 + (32 * RESOURCE_COUNT) + 32 + (8 * ITEM_COUNT) + 1;
}
