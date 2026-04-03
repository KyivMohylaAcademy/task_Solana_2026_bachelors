use anchor_lang::prelude::*;

/// The total number of resource mints managed by the game.
pub const RESOURCE_COUNT: usize = 6;
/// The total number of craftable item types.
pub const ITEM_COUNT: usize = 4;
/// The on-chain cooldown, in seconds, between resource searches.
pub const SEARCH_COOLDOWN_SECONDS: i64 = 60;

/// Seed used for the global game configuration PDA.
pub const GAME_CONFIG_SEED: &[u8] = b"game-config";
/// Seed used for the resource mint authority PDA.
pub const RESOURCE_AUTHORITY_SEED: &[u8] = b"resource-authority";
/// Seed prefix used for resource mint PDAs.
pub const RESOURCE_MINT_SEED: &[u8] = b"resource-mint";
/// Seed used for per-player search state PDAs.
pub const PLAYER_SEED: &[u8] = b"player";
/// Seed used for the search CPI authority PDA.
pub const SEARCH_AUTHORITY_SEED: &[u8] = b"search-authority";
/// Seed used for the crafting CPI authority PDA.
pub const CRAFTING_AUTHORITY_SEED: &[u8] = b"crafting-authority";
/// Seed used for the item NFT mint/update authority PDA.
pub const ITEM_AUTHORITY_SEED: &[u8] = b"item-authority";
/// Seed prefix used for per-item metadata PDAs.
pub const ITEM_METADATA_SEED: &[u8] = b"item-metadata";
/// Seed used for the marketplace CPI authority PDA.
pub const MARKETPLACE_AUTHORITY_SEED: &[u8] = b"marketplace-authority";
/// Seed prefix used for item listing PDAs.
pub const LISTING_SEED: &[u8] = b"listing";
/// Seed used for the MagicToken mint authority PDA.
pub const MAGIC_AUTHORITY_SEED: &[u8] = b"magic-authority";
/// Seed used for the MagicToken mint PDA.
pub const MAGIC_TOKEN_MINT_SEED: &[u8] = b"magic-token-mint";

/// Canonical program id for the resource manager program.
pub const RESOURCE_MANAGER_ID: Pubkey = pubkey!("FwRhimCPgRKjDSJ9io1r9r4AMGeXUdfzZqoqdYyjZpSt");
/// Canonical program id for the item NFT program.
pub const ITEM_NFT_ID: Pubkey = pubkey!("5MHy1p3EFXXQXvJjBeqJfSVwKzi2qnGCVKkV3vBYt1d7");
/// Canonical program id for the crafting program.
pub const CRAFTING_ID: Pubkey = pubkey!("2sBgFj6GYAX5UAgnnYakKLnMMmtAjD7nF525kenqHxaP");
/// Canonical program id for the search program.
pub const SEARCH_ID: Pubkey = pubkey!("2TLQQzxvsbNCSFL847pXGog5VYvQ9kvZVkSW25cKcQsA");
/// Canonical program id for the marketplace program.
pub const MARKETPLACE_ID: Pubkey = pubkey!("C36bEqBzp8XSQpLxPdbX2fphsnNMibKJZpAvhtB5GGmB");
/// Canonical program id for the MagicToken program.
pub const MAGIC_TOKEN_ID: Pubkey = pubkey!("4Y2EU2aWGKNfRZH5TzabeZcc8dmNELcxQt6SMEgYqLGk");

/// The six supported resource types.
#[repr(u8)]
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum ResourceType {
    Wood = 0,
    Iron = 1,
    Gold = 2,
    Leather = 3,
    Stone = 4,
    Diamond = 5,
}

impl TryFrom<u8> for ResourceType {
    type Error = ProgramError;

    fn try_from(value: u8) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Wood),
            1 => Ok(Self::Iron),
            2 => Ok(Self::Gold),
            3 => Ok(Self::Leather),
            4 => Ok(Self::Stone),
            5 => Ok(Self::Diamond),
            _ => Err(ProgramError::InvalidArgument),
        }
    }
}

/// The four supported crafted item types.
#[repr(u8)]
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum ItemType {
    Saber = 0,
    Staff = 1,
    Armor = 2,
    Bracelet = 3,
}

impl TryFrom<u8> for ItemType {
    type Error = ProgramError;

    fn try_from(value: u8) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Saber),
            1 => Ok(Self::Staff),
            2 => Ok(Self::Armor),
            3 => Ok(Self::Bracelet),
            _ => Err(ProgramError::InvalidArgument),
        }
    }
}

/// Derives a single-seed PDA owned by a foreign program.
pub fn derive_foreign_authority(seed: &[u8], program_id: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[seed], program_id)
}

/// Derives the PDA for a resource mint by index.
pub fn derive_resource_mint(index: u8) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[RESOURCE_MINT_SEED, &[index]], &RESOURCE_MANAGER_ID)
}

/// Derives the PDA for the MagicToken mint.
pub fn derive_magic_token_mint() -> (Pubkey, u8) {
    Pubkey::find_program_address(&[MAGIC_TOKEN_MINT_SEED], &MAGIC_TOKEN_ID)
}

/// Derives the PDA for a marketplace listing tied to one item mint.
pub fn derive_listing(item_mint: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[LISTING_SEED, item_mint.as_ref()], &MARKETPLACE_ID)
}

/// Returns the Token-2022 metadata fields for a base resource.
pub fn resource_profile(resource_type: ResourceType) -> (&'static str, &'static str, &'static str) {
    match resource_type {
        ResourceType::Wood => ("WOOD", "WOOD", ""),
        ResourceType::Iron => ("IRON", "IRON", ""),
        ResourceType::Gold => ("GOLD", "GOLD", ""),
        ResourceType::Leather => ("LEATHER", "LEATHER", ""),
        ResourceType::Stone => ("STONE", "STONE", ""),
        ResourceType::Diamond => ("DIAMOND", "DIAMOND", ""),
    }
}

/// Returns the Metaplex metadata fields for a crafted NFT item.
pub fn item_profile(item_type: ItemType) -> (&'static str, &'static str, &'static str) {
    match item_type {
        ItemType::Saber => ("Шабля козака", "SABER", ""),
        ItemType::Staff => ("Посох старійшини", "STAFF", ""),
        ItemType::Armor => ("Броня характерника", "ARMOR", ""),
        ItemType::Bracelet => ("Бойовий браслет", "BRACELET", ""),
    }
}
