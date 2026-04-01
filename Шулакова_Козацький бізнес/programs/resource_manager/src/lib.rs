use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{self, Burn, Mint, MintTo, TokenAccount, TransferChecked};

declare_id!("G5AyDeysXW9aZohFtEH37M1TavtqgysnStJhkQVCNxtK");

/// Program id of the `search` program used for CPI caller checks.
pub const SEARCH_PROGRAM_ID: Pubkey = pubkey!("9n7vWXyeeTH8Qv4zC6mFFhEeGjwbG1LKDV5ni5H6tEEp");
/// Program id of the `crafting` program used for CPI caller checks.
pub const CRAFTING_PROGRAM_ID: Pubkey = pubkey!("dtxvpAKVWntxiLckJyX2CBuB7B3cFxqwSQsGQkd97kG");

/// Seed for the game config PDA.
pub const GAME_CONFIG_SEED: &[u8] = b"game-config";
/// Seed for resource mint authority PDA.
pub const RESOURCE_AUTHORITY_SEED: &[u8] = b"resource-authority";
/// Seed for search authority PDA.
pub const SEARCH_AUTHORITY_SEED: &[u8] = b"search-authority";
/// Seed for crafting authority PDA.
pub const CRAFTING_AUTHORITY_SEED: &[u8] = b"crafting-authority";

#[program]
pub mod resource_manager {
    use super::*;

    /// Initializes shared game configuration.
    pub fn initialize_game(
        ctx: Context<InitializeGame>,
        resource_mints: [Pubkey; 6],
        magic_token_mint: Pubkey,
        item_prices: [u64; 4],
    ) -> Result<()> {
        validate_item_prices(&item_prices)?;
        let game_config = &mut ctx.accounts.game_config;
        game_config.admin = ctx.accounts.admin.key();
        game_config.resource_mints = resource_mints;
        game_config.magic_token_mint = magic_token_mint;
        game_config.item_prices = item_prices;
        game_config.bump = ctx.bumps.game_config;
        Ok(())
    }

    /// Updates fixed marketplace prices for all item types.
    pub fn update_item_prices(
        ctx: Context<UpdateItemPrices>,
        new_item_prices: [u64; 4],
    ) -> Result<()> {
        validate_item_prices(&new_item_prices)?;
        ctx.accounts.game_config.item_prices = new_item_prices;
        Ok(())
    }

    /// Mints resource amounts into owner's Token-2022 accounts.
    /// Callable only from Search or Crafting authority PDAs.
    pub fn mint_resources<'info>(
        ctx: Context<'_, '_, 'info, 'info, MintResources<'info>>,
        amounts: [u64; 6],
    ) -> Result<()> {
        validate_caller(ctx.accounts.caller_authority.key())?;
        let owner = ctx.accounts.owner.key();
        let resource_mints = ctx.accounts.game_config.resource_mints;
        validate_resource_accounts_from_remaining(
            resource_mints,
            owner,
            &ctx.remaining_accounts,
        )?;

        let authority_bump = ctx.bumps.resource_authority;
        let authority_seeds: &[&[u8]] = &[RESOURCE_AUTHORITY_SEED, &[authority_bump]];
        let signer_seeds: &[&[&[u8]]] = &[authority_seeds];

        for (i, amount) in amounts.iter().enumerate() {
            if *amount == 0 {
                continue;
            }
            let mint_info = ctx.remaining_accounts[i].clone();
            let owner_ata_info = ctx.remaining_accounts[6 + i].clone();

            let cpi_accounts = MintTo {
                mint: mint_info,
                to: owner_ata_info,
                authority: ctx.accounts.resource_authority.to_account_info(),
            };
            let cpi_ctx = CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                cpi_accounts,
                signer_seeds,
            );
            token_interface::mint_to(cpi_ctx, *amount)?;
        }

        Ok(())
    }

    /// Burns resource amounts from owner's Token-2022 accounts.
    /// Callable only from Crafting authority PDA.
    pub fn burn_resources<'info>(
        ctx: Context<'_, '_, 'info, 'info, BurnResources<'info>>,
        amounts: [u64; 6],
    ) -> Result<()> {
        let expected_crafting =
            Pubkey::find_program_address(&[CRAFTING_AUTHORITY_SEED], &CRAFTING_PROGRAM_ID).0;
        require_keys_eq!(
            ctx.accounts.caller_authority.key(),
            expected_crafting,
            ResourceManagerError::UnauthorizedBurner
        );

        let owner = ctx.accounts.owner.key();
        let resource_mints = ctx.accounts.game_config.resource_mints;
        validate_resource_accounts_from_remaining(
            resource_mints,
            owner,
            &ctx.remaining_accounts,
        )?;

        for (i, amount) in amounts.iter().enumerate() {
            if *amount == 0 {
                continue;
            }
            let mint_info = ctx.remaining_accounts[i].clone();
            let owner_ata_info = ctx.remaining_accounts[6 + i].clone();

            let cpi_accounts = Burn {
                mint: mint_info,
                from: owner_ata_info,
                authority: ctx.accounts.owner.to_account_info(),
            };
            let cpi_ctx =
                CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
            token_interface::burn(cpi_ctx, *amount)?;
        }

        Ok(())
    }

    /// Transfers one selected resource between players.
    pub fn transfer_resource(
        ctx: Context<TransferResource>,
        resource_id: u8,
        amount: u64,
    ) -> Result<()> {
        require!(amount > 0, ResourceManagerError::InvalidAmount);
        validate_resource_id(resource_id)?;

        require_keys_eq!(
            ctx.accounts.resource_mint.key(),
            ctx.accounts.game_config.resource_mints[resource_id as usize],
            ResourceManagerError::InvalidResourceMint
        );
        require_keys_eq!(
            ctx.accounts.from_owner_resource_ata.mint,
            ctx.accounts.resource_mint.key(),
            ResourceManagerError::InvalidOwnerTokenAccount
        );
        require_keys_eq!(
            ctx.accounts.to_owner_resource_ata.mint,
            ctx.accounts.resource_mint.key(),
            ResourceManagerError::InvalidOwnerTokenAccount
        );
        require_keys_eq!(
            ctx.accounts.from_owner_resource_ata.owner,
            ctx.accounts.from_owner.key(),
            ResourceManagerError::InvalidOwnerTokenAccount
        );
        require_keys_eq!(
            ctx.accounts.to_owner_resource_ata.owner,
            ctx.accounts.to_owner.key(),
            ResourceManagerError::InvalidOwnerTokenAccount
        );

        let cpi_accounts = TransferChecked {
            from: ctx.accounts.from_owner_resource_ata.to_account_info(),
            mint: ctx.accounts.resource_mint.to_account_info(),
            to: ctx.accounts.to_owner_resource_ata.to_account_info(),
            authority: ctx.accounts.from_owner.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        token_interface::transfer_checked(cpi_ctx, amount, 0)?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeGame<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + GameConfig::LEN,
        seeds = [GAME_CONFIG_SEED],
        bump
    )]
    pub game_config: Account<'info, GameConfig>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateItemPrices<'info> {
    #[account(
        mut,
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump,
        has_one = admin
    )]
    pub game_config: Account<'info, GameConfig>,
    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct MintResources<'info> {
    #[account(
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump
    )]
    pub game_config: Account<'info, GameConfig>,
    /// CHECK: key is used for ATA owner checks.
    pub owner: UncheckedAccount<'info>,
    pub caller_authority: Signer<'info>,
    /// CHECK: PDA mint authority for all resource mints.
    #[account(seeds = [RESOURCE_AUTHORITY_SEED], bump)]
    pub resource_authority: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token2022>,
}

#[derive(Accounts)]
pub struct BurnResources<'info> {
    #[account(
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump
    )]
    pub game_config: Account<'info, GameConfig>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub caller_authority: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
}

#[derive(Accounts)]
pub struct TransferResource<'info> {
    #[account(
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump
    )]
    pub game_config: Account<'info, GameConfig>,
    #[account(mut)]
    pub from_owner: Signer<'info>,
    /// CHECK: used for ownership checks only.
    pub to_owner: UncheckedAccount<'info>,
    #[account(mut)]
    pub resource_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub from_owner_resource_ata: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub to_owner_resource_ata: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Program<'info, Token2022>,
}

/// Global game configuration account.
#[account]
pub struct GameConfig {
    pub admin: Pubkey,
    pub resource_mints: [Pubkey; 6],
    pub magic_token_mint: Pubkey,
    pub item_prices: [u64; 4],
    pub bump: u8,
}

impl GameConfig {
    pub const LEN: usize = 32 + (32 * 6) + 32 + (8 * 4) + 1;
}

fn validate_caller(caller: Pubkey) -> Result<()> {
    let search_authority = Pubkey::find_program_address(&[SEARCH_AUTHORITY_SEED], &SEARCH_PROGRAM_ID).0;
    let crafting_authority =
        Pubkey::find_program_address(&[CRAFTING_AUTHORITY_SEED], &CRAFTING_PROGRAM_ID).0;

    require!(
        caller == search_authority || caller == crafting_authority,
        ResourceManagerError::UnauthorizedMinter
    );

    Ok(())
}

fn validate_resource_accounts_from_remaining<'info>(
    resource_mints: [Pubkey; 6],
    owner: Pubkey,
    remaining_accounts: &'info [AccountInfo<'info>],
) -> Result<()> {
    require!(
        remaining_accounts.len() == 12,
        ResourceManagerError::InvalidRemainingAccounts
    );

    for i in 0..6 {
        let mint = InterfaceAccount::<Mint>::try_from(&remaining_accounts[i])?;
        let owner_ata = InterfaceAccount::<TokenAccount>::try_from(&remaining_accounts[6 + i])?;
        require_keys_eq!(
            mint.key(),
            resource_mints[i],
            ResourceManagerError::InvalidResourceMint
        );
        require!(mint.decimals == 0, ResourceManagerError::InvalidMintDecimals);
        require_keys_eq!(
            owner_ata.mint,
            mint.key(),
            ResourceManagerError::InvalidOwnerTokenAccount
        );
        require_keys_eq!(
            owner_ata.owner,
            owner,
            ResourceManagerError::InvalidOwnerTokenAccount
        );
    }
    Ok(())
}

fn validate_resource_id(resource_id: u8) -> Result<()> {
    require!(resource_id < 6, ResourceManagerError::InvalidResourceId);
    Ok(())
}

fn validate_item_prices(item_prices: &[u64; 4]) -> Result<()> {
    for price in item_prices {
        require!(*price > 0, ResourceManagerError::InvalidItemPrice);
    }
    Ok(())
}

#[error_code]
pub enum ResourceManagerError {
    #[msg("Resource id must be in range 0..5")]
    InvalidResourceId,
    #[msg("Amount must be greater than zero")]
    InvalidAmount,
    #[msg("Only search or crafting authorities can mint resources")]
    UnauthorizedMinter,
    #[msg("Only crafting authority can burn resources")]
    UnauthorizedBurner,
    #[msg("Invalid resource mint for selected slot")]
    InvalidResourceMint,
    #[msg("Resource mint decimals must be 0")]
    InvalidMintDecimals,
    #[msg("Player token account does not match required owner/mint")]
    InvalidOwnerTokenAccount,
    #[msg("Every item price must be greater than zero")]
    InvalidItemPrice,
    #[msg("Expected 12 remaining accounts: 6 mints then 6 owner token accounts")]
    InvalidRemainingAccounts,
}
