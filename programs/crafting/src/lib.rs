use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

pub use instructions::*;

declare_id!("4ggq4HGsAc7RPQmRmEeVWQqwFH89yZX6qxmmJe7bqyws");

#[program]
pub mod crafting {
    use super::*;

    pub fn craft_item(
        ctx: Context<CraftItem>,
        item_type: u8,
        item_nonce: u64,
    ) -> Result<()> {
        instructions::craft_item::craft_item_handler(ctx, item_type, item_nonce)
    }
}