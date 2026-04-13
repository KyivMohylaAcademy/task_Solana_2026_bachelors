use anchor_lang::prelude::*;

pub mod state;
pub use state::*;

mod instructions;
use instructions::*;

declare_id!("AHBFf8YRHEYrpdj4NJiWWFWGrFX8Nia47yA6RgGreB8k");

#[program]
pub mod item_nft {
    use super::*;

    /// Mint an NFT item to `recipient`. Only the `crafting` program may call this.
    pub fn mint_item_nft(
        ctx: Context<MintItemNft>,
        item_type: u8,
        uri: String,
    ) -> Result<()> {
        mint_item_nft::handler(ctx, item_type, uri)
    }

    /// Transfer `ItemMetadata` ownership to `new_owner`.
    /// Only the `marketplace` program may call this
    pub fn update_item_owner(ctx: Context<UpdateItemOwner>, new_owner: Pubkey) -> Result<()> {
        update_item_owner::handler(ctx, new_owner)
    }
}
