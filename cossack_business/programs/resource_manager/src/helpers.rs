use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount};

use crate::constants::{CRAFT_AUTH_SEED, CRAFT_PID, SEARCH_AUTH_SEED, SEARCH_PID};
use crate::errors::ResourceManagerError;

/// Verifies that the caller is either the search or crafting authority.
pub fn verify_minter(caller: Pubkey) -> Result<()> {
    let search_auth =
        Pubkey::find_program_address(&[SEARCH_AUTH_SEED], &SEARCH_PID).0;
    let craft_auth =
        Pubkey::find_program_address(&[CRAFT_AUTH_SEED], &CRAFT_PID).0;

    require!(
        caller == search_auth || caller == craft_auth,
        ResourceManagerError::UnauthorizedMinter
    );

    Ok(())
}

/// Validates remaining accounts contain the expected mints and matching ATAs.
pub fn check_remaining_accounts<'info>(
    accounts: &'info [AccountInfo<'info>],
    expected_mints: [Pubkey; 6],
    owner: Pubkey,
) -> Result<()> {
    require!(
        accounts.len() == 12,
        ResourceManagerError::InvalidRemainingAccounts
    );

    for i in 0..6 {
        let mint_acc = InterfaceAccount::<Mint>::try_from(&accounts[i])?;
        let ata_acc = InterfaceAccount::<TokenAccount>::try_from(&accounts[i + 6])?;

        require_keys_eq!(
            mint_acc.key(),
            expected_mints[i],
            ResourceManagerError::InvalidResourceMint
        );

        require!(
            mint_acc.decimals == 0,
            ResourceManagerError::InvalidMintDecimals
        );

        verify_token_account(&ata_acc, owner, mint_acc.key())?;
    }

    Ok(())
}

/// Verifies that a token account belongs to the expected owner and mint.
pub fn verify_token_account(
    ata: &InterfaceAccount<TokenAccount>,
    owner: Pubkey,
    mint: Pubkey,
) -> Result<()> {
    require_keys_eq!(
        ata.owner,
        owner,
        ResourceManagerError::InvalidOwnerTokenAccount
    );
    require_keys_eq!(
        ata.mint,
        mint,
        ResourceManagerError::InvalidOwnerTokenAccount
    );
    Ok(())
}

/// Ensures the resource index is within the valid range (0..5).
pub fn ensure_valid_resource(id: u8) -> Result<()> {
    require!(id < 6, ResourceManagerError::InvalidResourceId);
    Ok(())
}

/// Ensures all item prices are greater than zero.
pub fn ensure_prices_valid(prices: &[u64; 4]) -> Result<()> {
    for p in prices {
        require!(*p > 0, ResourceManagerError::InvalidItemPrice);
    }
    Ok(())
}