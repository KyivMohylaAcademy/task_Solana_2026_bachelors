use anchor_lang::prelude::*;

/// One active listing of an item
#[account]
#[derive(InitSpace)]
pub struct Listing {
    pub seller:    Pubkey,
    pub nft_mint:  Pubkey,
    pub item_type: u8,
    pub bump:      u8,
}

impl Listing {
    pub fn bump_arr(&self) -> [u8; 1] { [self.bump] }
}
