//! # Marketplace Program
//!
//! Allows players to sell crafted NFT items and receive MagicToken as payment.
//! This program stores the game's economic configuration (resource mints, MagicToken mint,
//! item prices) and orchestrates the sell flow via two CPIs.
//!
//! ## Sell Flow (CPI Chain)
//! ```text
//! marketplace::sell_item
//!   ├─ CPI #1: item_nft::burn_item
//!   │   └─ SPL Token Burn (seller signs as token owner)
//!   │   └─ ItemMetadata PDA closed (rent returned to seller)
//!   └─ CPI #2: magic_token::mint_magic_token
//!       └─ Token-2022 MintTo (MagicTokenAuthority PDA signs)
//! ```
//!
//! ## Game Config
//! The `GameConfig` PDA stores:
//! - 6 resource mint addresses (for reference)
//! - MagicToken mint address (validated when minting rewards)
//! - 4 item prices in MagicToken units
//!
//! ## MagicToken Replaceability
//! The MagicToken mint is stored in `GameConfig.magic_token_mint` and validated
//! via constraint. Any SPL Token-2022 mint can be used by reinitializing the config.
//!
//! ## Security
//! - `seller: Signer` ensures the player signs the transaction (owner check).
//! - `item_metadata.owner == seller` prevents selling items you don't own.
//! - `magic_token_mint == game_config.magic_token_mint` prevents mint spoofing.

use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("H8pxNN6vd73EUTBwPUWo9DHnEvQQRp5GLRwbd8MCZhZ4");

#[program]
pub mod marketplace {
    use super::*;

    /// Creates the `GameConfig` PDA with resource mint addresses, MagicToken mint,
    /// and item prices. Called once during game setup by the admin.
    pub fn initialize_game_config(
        ctx: Context<InitializeGameConfig>,
        resource_mints: [Pubkey; 6],
        magic_token_mint: Pubkey,
        item_prices: [u64; 4],
    ) -> Result<()> {
        instructions::initialize_game_config::initialize_game_config_handler(
            ctx,
            resource_mints,
            magic_token_mint,
            item_prices,
        )
    }

    /// Sells an NFT item: burns the NFT via item_nft CPI and mints MagicToken
    /// to the seller via magic_token CPI. Price is determined by `GameConfig.item_prices`.
    pub fn sell_item(ctx: Context<SellItem>) -> Result<()> {
        instructions::sell_item::sell_item_handler(ctx)
    }
}
