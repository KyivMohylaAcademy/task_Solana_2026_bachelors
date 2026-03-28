use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;

use instructions::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnT");

/// Програма керування токеном винагороди `MagicToken`.
/// Мінт цього токена дозволено лише через CPI з `marketplace`.
#[program]
pub mod magic_token {
    use super::*;

    /// Ініціалізує mint `MagicToken` як Token-2022 з metadata pointer.
    pub fn initialize_magic_token(ctx: Context<InitializeMagicToken>) -> Result<()> {
        instructions::initialize::handler(ctx)
    }

    /// Мінтить `MagicToken` на користь продавця після успішного продажу.
    pub fn mint_magic_token(ctx: Context<MintMagicToken>, amount: u64) -> Result<()> {
        instructions::mint_magic::handler(ctx, amount)
    }
}
