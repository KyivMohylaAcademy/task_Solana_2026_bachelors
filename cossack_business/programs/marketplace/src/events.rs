use anchor_lang::prelude::*;

#[event]
pub struct ItemSold {
    pub seller: Pubkey,
    pub buyer: Pubkey,
    pub item_type: u8,
    pub price: u64,
}

#[event]
pub struct ItemTraded {
    pub seller: Pubkey,
    pub buyer: Pubkey,
    pub item_type: u8,
    pub price: u64,
}