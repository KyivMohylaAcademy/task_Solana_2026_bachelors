use anchor_lang::prelude::*;

#[event]
pub struct ItemCrafted {
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub item_type: u8,
    pub consumed_recipe: [u64; 6],
}