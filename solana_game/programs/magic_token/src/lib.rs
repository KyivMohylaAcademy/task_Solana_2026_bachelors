use anchor_lang::prelude::*;

mod instructions;
use instructions::*;

declare_id!("7MqZonwzBaRYd3tChwm4tojvUn4QsPLxCP2G6uWfnjaX");

#[program]
pub mod magic_token {
    use super::*;

    /// Mint `amount` MagicToken to `recipient_ata`.
    /// Only the marketplace program may call this via CPI.
    pub fn mint_magic_token(ctx: Context<MintMagicToken>, amount: u64) -> Result<()> {
        handler(ctx, amount)
    }
}
