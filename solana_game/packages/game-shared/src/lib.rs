use anchor_lang::prelude::*;

pub const GAME_CONFIG_SEED: &[u8] = b"game_config";
pub const RESOURCE_MINT_AUTH_SEED: &[u8] = b"resource_mint_authority";
pub const MAGIC_MINT_AUTH_SEED: &[u8] = b"magic_mint_authority";
pub const PLAYER_SEED: &[u8] = b"player";
pub const ITEM_METADATA_SEED: &[u8] = b"item_metadata";
pub const LISTING_SEED: &[u8] = b"listing";
/// Seed every program uses to derive its own CPI-authority PDA
pub const CPI_AUTHORITY_SEED: &[u8] = b"cpi_authority";

/// Represents 6 fungible resource types
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum ResourceType {
    Wood = 0,
    Iron = 1,
    Gold = 2,
    Leather = 3,
    Stone = 4,
    Diamond = 5,
}

impl TryFrom<u8> for ResourceType {
    type Error = GameError;
    fn try_from(v: u8) -> std::result::Result<Self, Self::Error> {
        use ResourceType::*;
        match v {
            0 => Ok(Wood),
            1 => Ok(Iron),
            2 => Ok(Gold),
            3 => Ok(Leather),
            4 => Ok(Stone),
            5 => Ok(Diamond),
            _ => Err(GameError::InvalidResourceType),
        }
    }
}

impl ResourceType {
    pub const COUNT: usize = 6;

    pub fn name(self) -> &'static str {
        use ResourceType::*;
        match self {
            Wood => "Дерево",
            Iron => "Залізо",
            Gold => "Золото",
            Leather => "Шкіра",
            Stone => "Камінь",
            Diamond => "Алмаз"
        }
    }

    pub fn symbol(self) -> &'static str {
        use ResourceType::*;
        match self {
            Wood => "WOOD",
            Iron => "IRON",
            Gold => "GOLD",
            Leather => "LEATHER",
            Stone => "STONE",
            Diamond => "DIAMOND",
        }
    }
}

/// Represents craftable NFT items as u8
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum ItemType {
    /// Шабля козака
    CossackSaber = 0,
    /// Посох старійшини
    ElderStaff = 1,
    /// Броня характерника
    KharacternikArmor = 2,
    /// Бойовий браслет
    BattleBracelet = 3,
}

impl TryFrom<u8> for ItemType {
    type Error = GameError;
    fn try_from(v: u8) -> std::result::Result<Self, Self::Error> {
        use ItemType::*;
        match v {
            0 => Ok(CossackSaber),
            1 => Ok(ElderStaff),
            2 => Ok(KharacternikArmor),
            3 => Ok(BattleBracelet),
            _ => Err(GameError::InvalidItemType),
        }
    }
}

impl ItemType {
    pub const COUNT: usize = 4;

    pub fn name(self) -> &'static str {
        use ItemType::*;
        match self {
            CossackSaber => "Шабля козака",
            ElderStaff => "Посох старійшини",
            KharacternikArmor => "Броня характер.",
            BattleBracelet => "Бойовий браслет",
        }
    }

    pub fn symbol(self) -> &'static str {
        use ItemType::*;
        match self {
            CossackSaber => "SABER",
            ElderStaff => "STAFF",
            KharacternikArmor => "ARMOR",
            BattleBracelet => "BRACE",
        }
    }
}

/// Describes a pair of (resource, amount).
pub type Ingredient = (ResourceType, u64);

pub fn recipe(item: ItemType) -> &'static [Ingredient] {
    match item {
        ItemType::CossackSaber => &[
            (ResourceType::Iron, 3),
            (ResourceType::Wood, 1),
            (ResourceType::Leather, 1),
        ],
        ItemType::ElderStaff => &[
            (ResourceType::Wood, 2),
            (ResourceType::Gold, 1),
            (ResourceType::Diamond, 1),
        ],
        ItemType::KharacternikArmor => &[
            (ResourceType::Leather, 4),
            (ResourceType::Iron, 2),
            (ResourceType::Gold, 1),
        ],
        ItemType::BattleBracelet => &[
            (ResourceType::Iron, 4),
            (ResourceType::Gold, 2),
            (ResourceType::Diamond, 2),
        ],
    }
}

/// Minimum time between two search actions in seconds
pub const SEARCH_COOLDOWN_SECS: i64 = 60;

/// Number of resources granted per search
pub const SEARCH_RESOURCES_PER_CALL: u8 = 3;

/// Default MagicToken price of selling items
pub const DEFAULT_ITEM_PRICES: [u64; ItemType::COUNT] = [10, 15, 20, 25];

/// Validate that `caller` is the `[CPI_AUTHORITY_SEED]` PDA of at least one
/// of the given `authorized_programs`. Returns `UnauthorizedCaller` otherwise.
pub fn require_cpi_authority(caller: &Pubkey, authorized_programs: &[&Pubkey]) -> Result<()> {
    authorized_programs
        .iter()
        .map(|prog| Pubkey::find_program_address(&[CPI_AUTHORITY_SEED], prog))
        .find(|(address, _)| caller == address)
        .map(|_| ())
        .ok_or(error!(GameError::UnauthorizedCaller))
}

/// Mint specified amount of tokens via a PDA-signed CpiContext.
pub fn mint_with_signer<'info>(
    token_program: Pubkey,
    mint: AccountInfo<'info>,
    to: AccountInfo<'info>,
    authority: AccountInfo<'info>,
    signer_seeds: &[&[u8]],
    amount: u64,
) -> Result<()> {
    anchor_spl::token_interface::mint_to(
        CpiContext::new_with_signer(
            token_program,
            anchor_spl::token_interface::MintTo {
                mint,
                to,
                authority,
            },
            &[signer_seeds],
        ),
        amount,
    )
}

/// Enum specifying common error types
#[error_code]
pub enum GameError {
    #[msg("Invalid resource type")]
    InvalidResourceType,
    #[msg("Invalid item type")]
    InvalidItemType,
    #[msg("Search is on cooldown")]
    SearchOnCooldown,
    #[msg("Insufficient resources for crafting")]
    InsufficientResources,
    #[msg("Unauthorized CPI caller")]
    UnauthorizedCaller,
    #[msg("Unauthorized – not the admin")]
    NotAdmin,
    #[msg("Unauthorized – not the item owner")]
    NotOwner,
    #[msg("Listing already active")]
    AlreadyListed,
    #[msg("Item price overflow")]
    PriceOverflow,
}
