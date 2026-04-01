use anchor_lang::prelude::*;

#[event]
pub struct ItemSaleRequested {
    pub owner: Pubkey,
    pub item_type: u8,
    pub item_mint: Pubkey,
    pub reward_amount: u64,
}