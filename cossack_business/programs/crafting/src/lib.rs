use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod utils;

pub use constants::*;
pub use errors::CraftingError;
pub use events::ItemCrafted;

use instructions::*;

declare_id!("47zgvNKykNq7B32a7bGmjCeees9EVzqLMY4swevkZQq7");

#[program]
pub mod crafting {
    use super::*;

    /// Burns resources via resource_manager and mints an NFT via item_nft.
    pub fn craft_item<'info>(
        ctx: Context<'_, '_, '_, 'info, CraftItem<'info>>,
        item_type: u8,
        uri: String,
    ) -> Result<()> {
        handler(ctx, item_type, uri)
    }
}