use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod recipes;

use instructions::*;

declare_id!("DTZuLBfdaxkydrkw3XpuTFSpABa1aJyLiNxMgZePnW2N");

/// Програма крафту предметів гри «Козацький бізнес».
/// Перевіряє рецепт, спалює потрібні ресурси та ініціює мінт NFT-предмета.
#[program]
pub mod crafting {
    use super::*;

    /// Створює предмет вказаного типу зі спаленням ресурсів за відповідним рецептом.
    pub fn craft_item<'info>(
        ctx: Context<'_, '_, '_, 'info, CraftItem<'info>>,
        item_type: u8,
    ) -> Result<()> {
        instructions::craft_item::handler(ctx, item_type)
    }
}
