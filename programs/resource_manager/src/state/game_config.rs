use anchor_lang::prelude::*;

/// Seed-префікс PDA глобальної конфігурації гри.
pub const GAME_CONFIG_SEED: &[u8] = b"game_config";
/// Seed-префікс PDA з правом мінту базових ресурсів.
pub const MINT_AUTHORITY_SEED: &[u8] = b"mint_authority";
/// Seed-префікс PDA mint-акаунтів базових ресурсів.
pub const RESOURCE_MINT_SEED: &[u8] = b"resource_mint";

/// Глобальна конфігурація гри.
/// Містить адреси ресурсних mint-акаунтів, mint `MagicToken` і ціни предметів.
#[account]
#[derive(InitSpace)]
pub struct GameConfig {
    /// Публічний ключ адміністратора гри.
    pub admin: Pubkey,

    /// Адреси шести mint-акаунтів ресурсів у порядку
    /// `WOOD, IRON, GOLD, LEATHER, STONE, DIAMOND`.
    pub resource_mints: [Pubkey; 6],

    /// Адреса mint-акаунта `MagicToken`.
    pub magic_token_mint: Pubkey,

    /// Ціни предметів у `MagicToken` у порядку
    /// `Saber, Staff, Armor, Bracelet`.
    pub item_prices: [u64; 4],

    /// Bump PDA цього акаунта.
    pub bump: u8,
}

/// Назви базових ресурсів.
pub const RESOURCE_NAMES: [&str; 6] = ["Wood", "Iron", "Gold", "Leather", "Stone", "Diamond"];

/// Символи ресурсів.
pub const RESOURCE_SYMBOLS: [&str; 6] = ["WOOD", "IRON", "GOLD", "LEATHER", "STONE", "DIAMOND"];

/// URI метаданих базових ресурсів.
pub const RESOURCE_URIS: [&str; 6] = [
    "https://example.com/cossack-business/resources/wood.json",
    "https://example.com/cossack-business/resources/iron.json",
    "https://example.com/cossack-business/resources/gold.json",
    "https://example.com/cossack-business/resources/leather.json",
    "https://example.com/cossack-business/resources/stone.json",
    "https://example.com/cossack-business/resources/diamond.json",
];

/// Загальна кількість базових ресурсів у грі.
pub const RESOURCE_COUNT: usize = 6;
