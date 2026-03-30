use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("E2dxiFTvhxVK5DdxieeNPh14EfYmBE2vCwkehkHtzUEC");

/// Програма пошуку ресурсів гри «Козацький бізнес».
/// Реєструє гравців і дозволяє виконувати пошук ресурсів із ончейн-кулдауном.
#[program]
pub mod search {
    use super::*;

    /// Реєструє нового гравця та створює його PDA-акаунт.
    pub fn register_player(ctx: Context<RegisterPlayer>) -> Result<()> {
        instructions::register_player::handler(ctx)
    }

    /// Запускає пошук ресурсів з урахуванням кулдауну та мінтить знайдені ресурси.
    pub fn search_resources<'info>(
        ctx: Context<'_, '_, '_, 'info, SearchResources<'info>>,
    ) -> Result<()> {
        instructions::search_resources::handler(ctx)
    }
}
