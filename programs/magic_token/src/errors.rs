use anchor_lang::prelude::*;

/// Помилки програми `MagicToken`.
#[error_code]
pub enum MagicTokenError {
    /// Інструкцію викликала не програма `marketplace`.
    #[msg("Неавторизований виклик: мінтити MagicToken може лише marketplace")]
    UnauthorizedCaller,
    /// Передано неправильний токен-акаунт для отримання `MagicToken`.
    #[msg("Невалідний акаунт отримувача MagicToken")]
    InvalidTokenAccount,
}
