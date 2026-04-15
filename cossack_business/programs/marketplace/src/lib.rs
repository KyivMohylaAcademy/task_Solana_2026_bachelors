use anchor_lang::prelude::*;

// ── Module declarations ───────────────────────────────────────────────────────
pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;

use instructions::*;

declare_id!("F6sDvWNL5wdprvhaoMwPXCYLmpTzXtRLZBkKnhymUkzy");

#[program]
pub mod marketplace {
    use super::*;

    /// Burns an NFT item and pays the seller in MagicToken.
    pub fn buy_item(ctx: Context<BuyItem>) -> Result<()> {
        instructions::buy_item::handler(ctx)
    }

    /// Player-to-player trade: NFT for MagicToken.
    pub fn trade_item(ctx: Context<TradeItem>) -> Result<()> {
        instructions::trade_item::handler(ctx)
    }
}