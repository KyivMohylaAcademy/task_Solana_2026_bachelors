use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

pub use instructions::*;
pub use state::*;

declare_id!("B9KVF4Xg2hd9jYriYZbffVMuErWoqZLtgUsRtfsp5nXc");

#[program]
pub mod item_nft {
    use super::*;

    /// Creates item metadata and mints one NFT item token to the owner's ATA.
    pub fn mint_item_nft(
        ctx: Context<MintItemNft>,
        item_type: u8,
        item_nonce: u64,
    ) -> Result<()> {
        instructions::mint_item_nft::mint_item_nft_handler(ctx, item_type, item_nonce)
    }
}