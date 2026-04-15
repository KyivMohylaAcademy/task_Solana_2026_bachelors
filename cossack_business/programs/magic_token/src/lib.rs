use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod instructions;

use instructions::*;

declare_id!("7eqgy4wv6v7WEfsnAAm9Pu2xaFQeCqK8KoQkBLichRKN");

#[program]
pub mod magic_token {
    use super::*;

    /// Mint MagicToken as reward after marketplace settlement
    pub fn mint_from_marketplace(
        ctx: Context<MintFromMarketplace>,
        amount: u64,
    ) -> Result<()> {
        mint_from_marketplace::handler(ctx, amount)
    }
}