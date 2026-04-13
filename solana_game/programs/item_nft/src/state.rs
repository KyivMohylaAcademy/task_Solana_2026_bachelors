use anchor_lang::prelude::*;

/// On-chain record linking an NFT mint to its game item type and owner
#[account]
#[derive(InitSpace)]
pub struct ItemMetadata {
    pub item_type: u8,
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}

impl ItemMetadata {
    pub fn init(&mut self, item_type: u8, owner: Pubkey, mint: Pubkey, bump: u8) {
        self.item_type = item_type;
        self.owner = owner;
        self.mint = mint;
        self.bump = bump;
    }
}
