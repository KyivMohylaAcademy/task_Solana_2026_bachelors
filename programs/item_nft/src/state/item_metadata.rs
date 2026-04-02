use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct ItemMetadata {
    pub item_type: u8,
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}