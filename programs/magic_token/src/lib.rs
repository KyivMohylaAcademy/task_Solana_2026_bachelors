//! # MagicToken Program
//!
//! Manages the MagicToken — an SPL Token-2022 fungible token that serves as the
//! in-game currency in the "Cossack Business" game. Players earn MagicToken by
//! selling crafted NFT items on the marketplace.
//!
//! ## Key Properties
//! - Uses Token-2022 standard with the MetadataPointer extension for on-chain metadata.
//! - The MagicToken mint can be replaced with any SPL Token for testing —
//!   the `GameConfig` in the marketplace program stores the mint address dynamically.
//! - Minting is controlled by the `MagicTokenAuthority` PDA, which signs `MintTo` CPIs.
//!
//! ## PDA Architecture
//! - `MagicTokenAuthority` PDA (seed: `"magic_token_authority"`) — singleton that stores
//!   the admin pubkey, the mint address, and the PDA bump. Acts as the mint authority.
//!
//! ## CPI Flow
//! - `mint_magic_token` is called via CPI from the `marketplace` program's `sell_item`
//!   instruction to reward sellers with MagicToken.

use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

pub use constants::*;
pub use state::*;

use instructions::*;

declare_id!("HY4hWFzgCFfzDef5W26ugUKPx6Pg5kuVgLMuda5HYFH3");

#[program]
pub mod magic_token {
    use super::*;

    /// Creates the `MagicTokenAuthority` PDA and links it to the pre-created Token-2022 mint.
    /// `authorized_minter` is the program ID allowed to call `mint_magic_token` via CPI
    /// (the marketplace program). Must be called once during setup.
    pub fn initialize_authority(
        ctx: Context<InitializeMagicAuthority>,
        authorized_minter: Pubkey,
    ) -> Result<()> {
        instructions::initialize_authority::initialize_authority_handler(ctx, authorized_minter)
    }

    /// Writes on-chain metadata (name, symbol, URI) to the MagicToken mint
    /// using the Token-2022 metadata interface. Called once after `initialize_authority`.
    pub fn initialize_metadata(
        ctx: Context<InitializeMetadata>,
        name: String,
        symbol: String,
        uri: String,
    ) -> Result<()> {
        instructions::initialize_metadata::initialize_metadata_handler(ctx, name, symbol, uri)
    }

    /// Mints `amount` MagicToken to a player's Token-2022 associated token account.
    /// Called via CPI from the `marketplace` program when a player sells an NFT item.
    /// The `MagicTokenAuthority` PDA signs the mint operation.
    pub fn mint_magic_token(ctx: Context<MintMagicToken>, amount: u64) -> Result<()> {
        instructions::mint_magic_token::mint_magic_token_handler(ctx, amount)
    }
}
