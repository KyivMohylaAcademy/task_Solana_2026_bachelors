use anchor_lang::prelude::*;

#[error_code]
pub enum ItemError {
    #[msg("Item category index must be 0-3")]
    InvalidItemCategory,
    #[msg("Crafting authority verification failed")]
    UnauthorizedCrafting,
    #[msg("Marketplace authority verification failed")]
    UnauthorizedMarketplace,
    #[msg("Caller is not the valid item owner")]
    OwnerMismatch,
    #[msg("Cannot send item to existing owner")]
    CircularTransfer,
    #[msg("State mismatch: Mint address incorrect")]
    MintMismatch,
    #[msg("ATA validation failed: Incorrect owner")]
    AtaOwnerMismatch,
    #[msg("ATA validation failed: Incorrect mint")]
    AtaMintMismatch,
    #[msg("URI metadata field cannot be empty")]
    EmptyUri,
    #[msg("ATA must have zero balance for new minting")]
    AtaNotEmpty,
    #[msg("Metaplex Metadata PDA address invalid")]
    MetadataPdaMismatch,
    #[msg("Metaplex Master Edition PDA address invalid")]
    EditionPdaMismatch,
}