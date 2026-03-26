use anchor_lang::prelude::*;

pub const RESOURCE_COUNT: usize = 6;
pub const ITEM_COUNT: usize = 4;
pub const GAME_CONFIG_SEED: &[u8] = b"game_config";
pub const PLAYER_SEED: &[u8] = b"player";
pub const SEARCH_COOLDOWN_SECONDS: i64 = 60;
pub const SEARCH_PROGRAM_ID_STR: &str = "29xzFzcHVF3y1M44psCdP1Wwc4VbjVgtsDg4JkssRYVZ";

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

#[error_code]
pub enum SharedError {
    #[msg("Resource kind is out of range.")]
    InvalidResourceKind,
    #[msg("Item kind is out of range.")]
    InvalidItemKind,
}
