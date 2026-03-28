use anchor_lang::prelude::*;

/// Префікс seed для PDA з ончейн-метаданими предмета.
pub const ITEM_METADATA_SEED: &[u8] = b"item";
/// Префікс seed для PDA, який виступає authority для NFT-мінтів.
pub const NFT_AUTHORITY_SEED: &[u8] = b"nft_authority";

/// Ончейн-метадані предмета, створеного в грі.
#[account]
#[derive(InitSpace)]
pub struct ItemMetadata {
    /// Тип предмета згідно з внутрішнім каталогом гри.
    pub item_type: u8,
    /// Поточний власник предмета на момент створення метаданих.
    pub owner: Pubkey,
    /// Адреса mint-акаунта NFT-предмета.
    pub mint: Pubkey,
    /// Bump PDA для цього акаунта.
    pub bump: u8,
}

/// Кількість підтримуваних типів предметів.
pub const ITEM_TYPE_COUNT: usize = 4;

/// Людинозрозумілі назви предметів для Metaplex metadata.
pub const ITEM_NAMES: [&str; 4] = [
    "Cossack Saber",
    "Elder Staff",
    "Characternik Armor",
    "Battle Bracelet",
];

/// Короткі символьні коди предметів для Metaplex metadata.
pub const ITEM_SYMBOLS: [&str; 4] = ["SABER", "STAFF", "ARMOR", "BRACELET"];

/// URI метаданих предметів.
pub const ITEM_URIS: [&str; 4] = [
    "https://example.com/cossack-business/items/saber.json",
    "https://example.com/cossack-business/items/staff.json",
    "https://example.com/cossack-business/items/armor.json",
    "https://example.com/cossack-business/items/bracelet.json",
];
