use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("B6DQx2snK3Bq3bMJa8CpsvHjd13xn9DiHG4YaVT5RHMG");

/// Програма маркетплейсу для продажу предметів гри.
/// Підтримує лістинг, делістинг і завершення продажу з винагородою в `MagicToken`.
#[program]
pub mod marketplace {
    use super::*;

    /// Виставляє NFT-предмет на продаж за ціною з конфігурації гри.
    pub fn list_item(ctx: Context<ListItem>) -> Result<()> {
        instructions::list_item::handler(ctx)
    }

    /// Завершує продаж: спалює NFT та нараховує продавцю `MagicToken`.
    pub fn buy_item(ctx: Context<BuyItem>) -> Result<()> {
        instructions::buy_item::handler(ctx)
    }

    /// Скасовує лістинг і повертає NFT продавцю.
    pub fn delist_item(ctx: Context<DelistItem>) -> Result<()> {
        instructions::delist_item::handler(ctx)
    }
}
