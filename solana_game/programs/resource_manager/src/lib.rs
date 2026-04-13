use anchor_lang::prelude::*;
use game_shared::{GameError, ItemType};

pub mod state;
pub use state::*;

mod instructions;
use instructions::*;

declare_id!("4rU7Ychxm4LUmzGBG7TExYu39ze2AGnTzrLksjoPvfPh");

/// Asserts that `signer` matches `GameConfig.admin`.
pub(crate) fn assert_admin(cfg: &GameConfig, signer: &Pubkey) -> Result<()> {
    require!(cfg.admin == *signer, GameError::NotAdmin);
    Ok(())
}

#[program]
pub mod resource_manager {
    use super::*;

    /// Create the GameConfig PDA with default item prices
    /// Called once by the admin before anything else.
    pub fn initialize_game(ctx: Context<InitializeGame>) -> Result<()> {
        initialize_game::handler(ctx)
    }

    /// Register authorised program IDs (admin only)
    pub fn register_programs(
        ctx: Context<AdminAction>,
        search_program: Pubkey,
        crafting_program: Pubkey,
        marketplace_program: Pubkey,
    ) -> Result<()> {
        admin::register_programs(ctx, search_program, crafting_program, marketplace_program)
    }

    /// Update item sale prices (admin only)
    pub fn update_item_prices(
        ctx: Context<AdminAction>,
        prices: [u64; ItemType::COUNT],
    ) -> Result<()> {
        admin::update_item_prices(ctx, prices)
    }

    /// Record an existing Token-2022 resource mint into GameConfig (admin only)
    pub fn register_resource_mint(
        ctx: Context<RegisterResourceMint>,
        resource_type: u8,
    ) -> Result<()> {
        register_mints::register_resource_mint(ctx, resource_type)
    }

    /// Record the MagicToken mint address (admin only)
    pub fn register_magic_token_mint(ctx: Context<RegisterMagicMint>) -> Result<()> {
        register_mints::register_magic_token_mint(ctx)
    }

    /// Mint `amount` of a resource token to `recipient_ata`
    pub fn mint_resource(
        ctx: Context<MintResource>,
        resource_type: u8,
        amount: u64,
    ) -> Result<()> {
        mint_resource::handler(ctx, resource_type, amount)
    }

    /// Burn `amount` of a resource token from `from_ata`
    pub fn burn_resource(
        ctx: Context<BurnResource>,
        _resource_type: u8,
        amount: u64,
    ) -> Result<()> {
        burn_resource::handler(ctx, amount)
    }
}
