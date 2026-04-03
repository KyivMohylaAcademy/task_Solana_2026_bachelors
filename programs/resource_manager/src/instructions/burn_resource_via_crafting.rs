use anchor_lang::prelude::*;
use anchor_spl::token_interface::{burn, Burn, Mint, TokenAccount, TokenInterface};
use game_common::{derive_foreign_authority, CRAFTING_AUTHORITY_SEED, CRAFTING_ID};

use crate::{errors::ResourceManagerError, state::GameConfig};

/// Accounts required for `crafting` to burn recipe inputs from a player.
#[derive(Accounts)]
pub struct BurnResourceViaCrafting<'info> {
    /// Player that owns the Token-2022 resource account being burned from.
    pub user: Signer<'info>,
    /// Immutable game config that maps resource indices to mint addresses.
    pub game_config: Account<'info, GameConfig>,
    /// PDA signer controlled by the `crafting` program.
    pub crafting_authority: Signer<'info>,
    /// The Token-2022 mint that will be decreased by this burn CPI.
    #[account(mut)]
    pub resource_mint: InterfaceAccount<'info, Mint>,
    /// The player's Token-2022 account holding the recipe inputs.
    #[account(mut)]
    pub player_resource_account: InterfaceAccount<'info, TokenAccount>,
    #[account(address = anchor_spl::token_interface::spl_token_2022::ID)]
    /// Token-2022 program that performs the burn.
    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(
    ctx: Context<BurnResourceViaCrafting>,
    resource_type: u8,
    amount: u64,
) -> Result<()> {
    require!(amount > 0, ResourceManagerError::InvalidAmount);
    let resource_index = resource_type as usize;
    require!(
        resource_index < game_common::RESOURCE_COUNT,
        ResourceManagerError::InvalidResourceType
    );

    let expected_crafting_authority =
        derive_foreign_authority(CRAFTING_AUTHORITY_SEED, &CRAFTING_ID).0;
    require_keys_eq!(
        ctx.accounts.crafting_authority.key(),
        expected_crafting_authority,
        ResourceManagerError::UnauthorizedCaller
    );
    require_keys_eq!(
        ctx.accounts.resource_mint.key(),
        ctx.accounts.game_config.resource_mints[resource_index],
        ResourceManagerError::InvalidResourceMint
    );
    require_keys_eq!(
        ctx.accounts.player_resource_account.mint,
        ctx.accounts.resource_mint.key(),
        ResourceManagerError::InvalidResourceMint
    );
    require_keys_eq!(
        ctx.accounts.player_resource_account.owner,
        ctx.accounts.user.key(),
        ResourceManagerError::InvalidTokenOwner
    );

    let cpi_accounts = Burn {
        mint: ctx.accounts.resource_mint.to_account_info(),
        from: ctx.accounts.player_resource_account.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    let cpi_context = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    burn(cpi_context, amount)
}
