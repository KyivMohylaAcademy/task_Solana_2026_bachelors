use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

pub use instructions::*;

declare_id!("4S9WTq5powDHQtBjCKDZvJgUDHib7XxbUkMQvqm3Zm7A");

#[program]
pub mod marketplace {
    use super::*;

    /// Validates a real item NFT sale request and mints MagicToken reward.
    pub fn sell_item(ctx: Context<SellItem>, item_type: u8) -> Result<()> {
        instructions::sell_item::sell_item_handler(ctx, item_type)
    }
}