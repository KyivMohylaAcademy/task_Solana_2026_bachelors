use anchor_lang::prelude::*;

/// Префікс seed для PDA лістингу.
pub const LISTING_SEED: &[u8] = b"listing";
/// Префікс seed для PDA authority маркетплейсу.
pub const MARKETPLACE_AUTHORITY_SEED: &[u8] = b"marketplace_authority";

/// Ончейн-дані лістингу предмета на маркетплейсі.
#[account]
#[derive(InitSpace)]
pub struct Listing {
    /// Продавець, який створив лістинг.
    pub seller: Pubkey,
    /// Mint NFT-предмета, що виставлений на продаж.
    pub nft_mint: Pubkey,
    /// Тип предмета, потрібний для визначення ціни.
    pub item_type: u8,
    /// Фіксована ціна продажу в `MagicToken`.
    pub price: u64,
    /// Bump PDA цього лістингу.
    pub bump: u8,
}
