use anchor_lang::prelude::*;

/// Помилки програми NFT-предметів.
#[error_code]
pub enum ItemNftError {
    /// Передано невідомий тип предмета.
    #[msg("Невалідний тип предмета, очікується значення в діапазоні 0-3")]
    InvalidItemType,
    /// Інструкцію викликано неавторизованою програмою або PDA.
    #[msg("Неавторизований виклик")]
    UnauthorizedCaller,
}
