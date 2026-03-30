use anchor_lang::prelude::*;

/// Помилки програми крафту.
#[error_code]
pub enum CraftingError {
    /// Передано невідомий тип предмета.
    #[msg("Невалідний тип предмета, очікується значення в діапазоні 0-3")]
    InvalidItemType,
    /// На гаманці гравця недостатньо ресурсів для рецепта.
    #[msg("Недостатньо ресурсів для крафту")]
    InsufficientResources,
    /// Передано неправильний набір `remaining_accounts`.
    #[msg("Невалідний набір remaining accounts для крафту")]
    InvalidRemainingAccounts,
    /// Передано некоректний акаунт глобальної конфігурації гри.
    #[msg("Невалідний акаунт конфігурації гри")]
    InvalidGameConfig,
}
