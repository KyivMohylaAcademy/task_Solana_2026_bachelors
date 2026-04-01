use anchor_lang::prelude::*;

#[error_code]
pub enum MarketplaceError {
    #[msg("Invalid item type.")]
    InvalidItemType,

    #[msg("Item metadata does not match the provided item type.")]
    ItemTypeMismatch,

    #[msg("Item metadata does not match the provided mint.")]
    ItemMintMismatch,

    #[msg("Seller is not the recorded owner of this item.")]
    InvalidItemOwner,

    #[msg("Seller token account does not hold this item mint.")]
    InvalidItemTokenAccount,

    #[msg("Seller does not own the NFT token in the provided ATA.")]
    ItemTokenMissing,
}