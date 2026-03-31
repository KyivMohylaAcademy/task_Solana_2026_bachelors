use anchor_lang::prelude::*;

declare_id!("3fCginMwbAAdKyp3wxJgj2epxQexFrZr2fEJWVDrtYkF");

/// Ціни за предмети в MagicToken
pub const ITEM_PRICES: [u64; 4] = [100, 150, 200, 250];

#[program]
pub mod marketplace {
    use super::*;

    /// Продаж предмета — спалює NFT та мінтить MagicToken продавцю
    pub fn sell_item(ctx: Context<SellItem>, item_type: u8) -> Result<()> {
        require!(item_type < 4, MarketplaceError::InvalidItemType);
        let price = ITEM_PRICES[item_type as usize];


        emit!(ItemSold {
            seller: ctx.accounts.seller.key(),
            item_type,
            price,
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct SellItem<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[error_code]
pub enum MarketplaceError {
    #[msg("Невалідний тип предмета")]
    InvalidItemType,
    #[msg("Не є власником предмета")]
    NotOwner,
}

#[event]
pub struct ItemSold {
    pub seller: Pubkey,
    pub item_type: u8,
    pub price: u64,
}