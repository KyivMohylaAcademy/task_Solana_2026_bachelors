use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnV");

/// Програма керування NFT-предметами гри «Козацький бізнес».
/// Відповідає за мінт і спалення NFT через Metaplex Token Metadata.
#[program]
pub mod item_nft {
    use super::*;

    /// Створює NFT-предмет вказаного типу.
    pub fn mint_item(ctx: Context<MintItem>, item_type: u8) -> Result<()> {
        instructions::mint_item::handler(ctx, item_type)
    }

    /// Спалює NFT-предмет.
    /// Викликається лише через CPI з програми `marketplace`.
    pub fn burn_item(ctx: Context<BurnItem>) -> Result<()> {
        instructions::burn_item::handler(ctx)
    }
}
