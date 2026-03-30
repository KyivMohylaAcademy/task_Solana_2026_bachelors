use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("FsLyXLCsbzZBtcXxgLHxDrEGsb1sUe1XGMnX2rwovbgd");

/// Програма керування базовими ресурсами гри.
/// Відповідає за створення mint-акаунтів, мінт і спалення ресурсів у форматі Token-2022.
#[program]
pub mod resource_manager {
    use super::*;

    /// Ініціалізує глобальну конфігурацію гри та зберігає ціни предметів.
    pub fn initialize_game(ctx: Context<InitializeGame>, item_prices: [u64; 4]) -> Result<()> {
        instructions::initialize::handle_initialize_game(ctx, item_prices)
    }

    /// Створює окремий mint базового ресурсу за його ідентифікатором.
    pub fn create_resource_mint(ctx: Context<CreateResourceMint>, resource_id: u8) -> Result<()> {
        instructions::initialize::handle_create_resource_mint(ctx, resource_id)
    }

    /// Реєструє mint `MagicToken` у глобальній конфігурації гри.
    pub fn set_magic_token_mint(ctx: Context<SetMagicTokenMint>) -> Result<()> {
        instructions::initialize::handle_set_magic_token_mint(ctx)
    }

    /// Мінтить ресурси на токен-акаунт гравця через CPI.
    pub fn mint_resource(ctx: Context<MintResource>, resource_id: u8, amount: u64) -> Result<()> {
        instructions::mint_resource::handler(ctx, resource_id, amount)
    }

    /// Спалює ресурси з токен-акаунта гравця через CPI.
    pub fn burn_resource(ctx: Context<BurnResource>, resource_id: u8, amount: u64) -> Result<()> {
        instructions::burn_resource::handler(ctx, resource_id, amount)
    }
}
