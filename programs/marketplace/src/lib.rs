use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("C36bEqBzp8XSQpLxPdbX2fphsnNMibKJZpAvhtB5GGmB");

#[program]
pub mod marketplace {
    use super::*;

    pub fn list_item(ctx: Context<ListItem>) -> Result<()> {
        instructions::list_item::handler(ctx)
    }

    pub fn purchase_item(ctx: Context<PurchaseItem>) -> Result<()> {
        instructions::purchase_item::handler(ctx)
    }

    pub fn sell_item(ctx: Context<SellItem>) -> Result<()> {
        instructions::sell_item::handler(ctx)
    }
}
