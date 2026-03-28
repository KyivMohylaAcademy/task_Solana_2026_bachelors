use anchor_lang::prelude::*;

/// Помилки програми пошуку ресурсів.
#[error_code]
pub enum SearchError {
    /// Повторний пошук виконано раніше завершення кулдауну.
    #[msg("Кулдаун пошуку ще не минув")]
    CooldownNotExpired,
    /// Операцію викликав не власник Player PDA.
    #[msg("Неавторизований виклик: підпис не належить власнику гравця")]
    Unauthorized,
    /// Передано некоректну кількість або порядок `remaining_accounts`.
    #[msg("Невалідний набір remaining accounts для пошуку")]
    InvalidRemainingAccounts,
    /// Передано неправильний акаунт глобальної конфігурації гри.
    #[msg("Невалідний акаунт конфігурації гри")]
    InvalidGameConfig,
}
