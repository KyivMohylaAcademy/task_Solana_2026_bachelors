use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("2sBgFj6GYAX5UAgnnYakKLnMMmtAjD7nF525kenqHxaP");

#[program]
pub mod crafting {
    use super::*;

    pub fn craft_item<'info>(
        ctx: Context<'_, '_, '_, 'info, CraftItem<'info>>,
        item_type: u8,
    ) -> Result<()> {
        instructions::craft_item::handler(ctx, item_type)
    }
}
