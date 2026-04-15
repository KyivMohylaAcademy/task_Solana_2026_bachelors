use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;
pub mod utils;

use instructions::*;

declare_id!("42d1cpnxQaisCLTcxtL8VmxYzgXoYudfpS3P1ko47u77");
#[program]
pub mod item_nft {
    use super::*;

    /// Mints a unique game item NFT and initializes its on-chain metadata.
    /// Restricted to the crafting program authority PDA.
    ///
    /// # Arguments
    /// * `owner`     - Pubkey of the intended NFT owner
    /// * `item_type` - Category index (0–3)
    /// * `name`      - Token metadata name
    /// * `symbol`    - Token metadata symbol
    /// * `uri`       - Off-chain metadata URI (must not be empty)
    pub fn mint_item_via_crafting(
        ctx: Context<MintItem>,
        owner: Pubkey,
        item_type: u8,
        name: String,
        symbol: String,
        uri: String,
    ) -> Result<()> {
        instructions::mint_item::handler(ctx, owner, item_type, name, symbol, uri)
    }

    /// Transfers an item NFT from the current owner to a new owner.
    /// Performs Thaw -> TransferChecked -> Freeze to safely move a frozen NFT.
    ///
    /// # Arguments
    /// * `new_owner` - Pubkey of the recipient
    pub fn transfer_item(ctx: Context<TransferItem>, new_owner: Pubkey) -> Result<()> {
        instructions::transfer_item::handler(ctx, new_owner)
    }

    /// Burns the NFT during a marketplace event.
    /// Restricted to the marketplace program authority PDA.
    /// Closes both the ATA and the ItemMetadata account.
    pub fn burn_for_marketplace(ctx: Context<BurnItem>) -> Result<()> {
        instructions::burn_item::handler(ctx)
    }
}