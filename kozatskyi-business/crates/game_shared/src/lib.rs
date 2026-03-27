use anchor_lang::prelude::*;

pub const RESOURCE_COUNT: usize = 6;
pub const ITEM_COUNT: usize = 4;
pub const GAME_CONFIG_SEED: &[u8] = b"game_config";
pub const PLAYER_SEED: &[u8] = b"player";
pub const ITEM_METADATA_SEED: &[u8] = b"item_metadata";
pub const MAGIC_TOKEN_AUTHORITY_SEED: &[u8] = b"magic_token_authority";
pub const MARKETPLACE_AUTHORITY_SEED: &[u8] = b"marketplace_authority";
pub const SEARCH_COOLDOWN_SECONDS: i64 = 60;
pub const SEARCH_PROGRAM_ID_STR: &str = "29xzFzcHVF3y1M44psCdP1Wwc4VbjVgtsDg4JkssRYVZ";
pub const MAGIC_TOKEN_PROGRAM_ID_STR: &str = "HJp4Mdz6KSffVHLFVppmAX4EmRni7YFWrMxVpp1b6E3B";
pub const MARKETPLACE_PROGRAM_ID_STR: &str = "9V4twoe4BPyb7k6DbmfvMG9V2h6dLWZ7wngxos2pXj2";

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum ResourceKind {
    Wood = 0,
    Iron = 1,
    Gold = 2,
    Leather = 3,
    Stone = 4,
    Diamond = 5,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum ItemKind {
    KozakSabre = 0,
    ElderStaff = 1,
    CharacteristicArmor = 2,
    BattleBracelet = 3,
}

impl TryFrom<u8> for ResourceKind {
    type Error = anchor_lang::error::Error;

    fn try_from(value: u8) -> Result<Self> {
        match value {
            0 => Ok(Self::Wood),
            1 => Ok(Self::Iron),
            2 => Ok(Self::Gold),
            3 => Ok(Self::Leather),
            4 => Ok(Self::Stone),
            5 => Ok(Self::Diamond),
            _ => err!(SharedError::InvalidResourceKind),
        }
    }
}

impl TryFrom<u8> for ItemKind {
    type Error = anchor_lang::error::Error;

    fn try_from(value: u8) -> Result<Self> {
        match value {
            0 => Ok(Self::KozakSabre),
            1 => Ok(Self::ElderStaff),
            2 => Ok(Self::CharacteristicArmor),
            3 => Ok(Self::BattleBracelet),
            _ => err!(SharedError::InvalidItemKind),
        }
    }
}

impl ItemKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::KozakSabre => "Шабля козака",
            Self::ElderStaff => "Посох старійшини",
            Self::CharacteristicArmor => "Броня характерника",
            Self::BattleBracelet => "Бойовий браслет",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Self::KozakSabre => "SABRE",
            Self::ElderStaff => "STAFF",
            Self::CharacteristicArmor => "ARMOR",
            Self::BattleBracelet => "BRACELET",
        }
    }

    pub fn uri(self) -> &'static str {
        match self {
            Self::KozakSabre => "https://example.com/kozatskyi-business/kozak-sabre.json",
            Self::ElderStaff => "https://example.com/kozatskyi-business/elder-staff.json",
            Self::CharacteristicArmor => {
                "https://example.com/kozatskyi-business/characteristic-armor.json"
            }
            Self::BattleBracelet => "https://example.com/kozatskyi-business/battle-bracelet.json",
        }
    }

    pub fn recipe(self) -> [u64; RESOURCE_COUNT] {
        match self {
            Self::KozakSabre => [1, 3, 0, 1, 0, 0],
            Self::ElderStaff => [2, 0, 1, 0, 0, 1],
            Self::CharacteristicArmor => [0, 2, 1, 4, 0, 0],
            Self::BattleBracelet => [0, 4, 2, 0, 0, 2],
        }
    }
}

#[error_code]
pub enum SharedError {
    #[msg("Resource kind is out of range.")]
    InvalidResourceKind,
    #[msg("Item kind is out of range.")]
    InvalidItemKind,
}
