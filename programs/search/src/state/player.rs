use anchor_lang::prelude::*;

/// Префікс seed для PDA гравця.
pub const PLAYER_SEED: &[u8] = b"player";
/// Префікс seed для PDA, який авторизує пошук ресурсів у CPI.
pub const SEARCH_AUTHORITY_SEED: &[u8] = b"search_authority";

/// PDA-акаунт гравця.
/// Зберігає власника та час останнього успішного пошуку ресурсів.
#[account]
#[derive(InitSpace)]
pub struct Player {
    /// Адреса гаманця гравця.
    pub owner: Pubkey,
    /// Unix timestamp останнього пошуку.
    pub last_search_timestamp: i64,
    /// Bump PDA цього акаунта.
    pub bump: u8,
}

/// Тривалість кулдауну між пошуками у production-режимі.
#[cfg(not(feature = "testing"))]
pub const SEARCH_COOLDOWN: i64 = 60;

/// Скорочений кулдаун для локальних тестів.
#[cfg(feature = "testing")]
pub const SEARCH_COOLDOWN: i64 = 2;

/// Кількість ресурсів, що видається за один пошук.
pub const RESOURCES_PER_SEARCH: usize = 3;
