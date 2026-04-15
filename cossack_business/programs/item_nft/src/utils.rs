use anchor_lang::prelude::*;
use crate::errors::ItemError;

/// Validates that the provided metadata and edition accounts
/// match the expected Metaplex PDA derivations.
pub fn check_metaplex_accounts(
    program_id: Pubkey,
    mint: Pubkey,
    metadata: Pubkey,
    edition: Pubkey,
) -> Result<()> {
    let (expected_metadata_key, _) = Pubkey::find_program_address(
        &[
            b"metadata",
            program_id.as_ref(),
            mint.as_ref(),
        ],
        &program_id,
    );

    let (expected_edition_key, _) = Pubkey::find_program_address(
        &[
            b"metadata",
            program_id.as_ref(),
            mint.as_ref(),
            b"edition",
        ],
        &program_id,
    );

    require_keys_eq!(
        metadata,
        expected_metadata_key,
        ItemError::MetadataPdaMismatch
    );

    require_keys_eq!(
        edition,
        expected_edition_key,
        ItemError::EditionPdaMismatch
    );

    Ok(())
}