use anchor_lang::prelude::*;

mod instructions;
use instructions::*;

declare_id!("CBLFi67Mbe1RfTrzWbzoipEKjvcDJZxKRgm71kTgMc9a");

#[program]
pub mod crafting {
    use super::*;

    /// Craft an NFT item by consuming the required resources.
    pub fn craft_item<'info>(
        ctx: Context<'info, CraftItem<'info>>,
        item_type: u8,
        nft_uri: String,
    ) -> Result<()> {
        handler(ctx, item_type, nft_uri)
    }
}
