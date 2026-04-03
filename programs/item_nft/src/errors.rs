use anchor_lang::prelude::*;

#[error_code]
pub enum ItemNftError {
    #[msg("Invalid item type")]
    InvalidItemType,
    #[msg("Caller is not authorized")]
    UnauthorizedCaller,
    #[msg("Invalid item mint")]
    InvalidItemMint,
    #[msg("Invalid metadata PDA")]
    InvalidMetadataPda,
    #[msg("Invalid master edition PDA")]
    InvalidMasterEditionPda,
    #[msg("Invalid item token account")]
    InvalidItemTokenAccount,
    #[msg("Invalid recipient token account")]
    InvalidRecipientTokenAccount,
    #[msg("Item ownership mismatch")]
    InvalidItemOwner,
    #[msg("NFT amount must be exactly one")]
    InvalidNftAmount,
}
