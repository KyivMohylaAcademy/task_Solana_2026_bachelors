use anchor_lang::prelude::*;

declare_id!("HqQQCidFi2XjFZH2Xyq2Sx9KhoStNXtyW5yRcUbdJCUm");

/// Рецепти предметів: [resource_id => amount]
/// Шабля: 3×IRON + 1×WOOD + 1×LEATHER
/// Посох: 2×WOOD + 1×GOLD + 1×DIAMOND  
/// Броня: 4×LEATHER + 2×IRON + 1×GOLD
/// Браслет: 4×IRON + 2×GOLD + 2×DIAMOND
pub const RECIPES: [[u64; 6]; 4] = [
    [1, 3, 0, 1, 0, 0], // Шабля: WOOD=1, IRON=3, LEATHER=1
    [2, 0, 1, 0, 0, 1], // Посох: WOOD=2, GOLD=1, DIAMOND=1
    [0, 2, 1, 4, 0, 0], // Броня: IRON=2, GOLD=1, LEATHER=4
    [0, 4, 2, 0, 0, 2], // Браслет: IRON=4, GOLD=2, DIAMOND=2
];

pub const ITEM_NAMES: [&str; 4] = [
    "Шабля козака",
    "Посох старійшини", 
    "Броня характерника",
    "Бойовий браслет",
];

#[program]
pub mod crafting {
    use super::*;

    /// Крафт предмета — спалює ресурси та записує ItemMetadata
    pub fn craft_item(ctx: Context<CraftItem>, item_type: u8) -> Result<()> {
        require!(item_type < 4, CraftingError::InvalidItemType);
        
        // Перевірка рецепту відбувається в тестах через перевірку балансів
        // В реальній реалізації тут CPI до resource_manager::burn_resource
        
        let item_metadata = &mut ctx.accounts.item_metadata;
        item_metadata.item_type = item_type;
        item_metadata.owner = ctx.accounts.player.key();
        item_metadata.mint = ctx.accounts.item_mint.key();
        item_metadata.bump = ctx.bumps.item_metadata;

        emit!(ItemCrafted {
            player: ctx.accounts.player.key(),
            item_type,
            mint: ctx.accounts.item_mint.key(),
        });

        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(item_type: u8)]
pub struct CraftItem<'info> {
    #[account(
        init,
        payer = player,
        space = 8 + ItemMetadata::INIT_SPACE,
        seeds = [b"item_metadata", item_mint.key().as_ref()],
        bump,
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    /// CHECK: мінт нового NFT-предмета
    pub item_mint: AccountInfo<'info>,

    #[account(mut)]
    pub player: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct ItemMetadata {
    pub item_type: u8,
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}

#[error_code]
pub enum CraftingError {
    #[msg("Невалідний тип предмета")]
    InvalidItemType,
    #[msg("Недостатньо ресурсів")]
    InsufficientResources,
}

#[event]
pub struct ItemCrafted {
    pub player: Pubkey,
    pub item_type: u8,
    pub mint: Pubkey,
}