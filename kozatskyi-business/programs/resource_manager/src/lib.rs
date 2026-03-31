use std::str::FromStr;

use anchor_lang::prelude::*;
use anchor_spl::token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface};
use game_shared::{
    ResourceKind, GAME_CONFIG_SEED, ITEM_COUNT, MAGIC_TOKEN_AUTHORITY_SEED,
    MAGIC_TOKEN_PROGRAM_ID_STR, RESOURCE_COUNT, SEARCH_PROGRAM_ID_STR,
};

declare_id!("2kwm1SqyZQqLyhnV6e9aFjBuf2xHorfWwKeszfq3Q2W5");

#[program]
pub mod resource_manager {
    use super::*;

    /// Initializes the global game configuration PDA together with all resource mints.
    pub fn initialize_game(
        ctx: Context<InitializeGame>,
        item_prices: [u64; ITEM_COUNT],
    ) -> Result<()> {
        let expected_magic_token_program = Pubkey::from_str(MAGIC_TOKEN_PROGRAM_ID_STR)
            .map_err(|_| error!(ResourceManagerError::InvalidMagicTokenProgram))?;
        require_keys_eq!(
            ctx.accounts.magic_token_program.key(),
            expected_magic_token_program,
            ResourceManagerError::InvalidMagicTokenProgram
        );

        let game_config = &mut ctx.accounts.game_config;
        game_config.admin = ctx.accounts.admin.key();
        game_config.resource_mints = [
            ctx.accounts.wood_mint.key(),
            ctx.accounts.iron_mint.key(),
            ctx.accounts.gold_mint.key(),
            ctx.accounts.leather_mint.key(),
            ctx.accounts.stone_mint.key(),
            ctx.accounts.diamond_mint.key(),
        ];
        game_config.magic_token_mint = ctx.accounts.magic_token_mint.key();
        game_config.item_prices = item_prices;
        game_config.bump = ctx.bumps.game_config;
        Ok(())
    }

    /// Mints one resource token to a player's Token-2022 account.
    pub fn mint_resource(ctx: Context<MintResource>, resource_kind: u8, amount: u64) -> Result<()> {
        require!(
            ctx.accounts.caller_authority.is_signer,
            ResourceManagerError::UnauthorizedMintCaller
        );

        let search_program_id = Pubkey::from_str(SEARCH_PROGRAM_ID_STR)
            .map_err(|_| error!(ResourceManagerError::UnauthorizedMintCaller))?;
        require_keys_eq!(
            *ctx.accounts.caller_authority.owner,
            search_program_id,
            ResourceManagerError::UnauthorizedMintCaller
        );

        let resource_kind = ResourceKind::try_from(resource_kind)?;
        let expected_mint = ctx.accounts.game_config.resource_mints[resource_kind as usize];
        require_keys_eq!(
            ctx.accounts.resource_mint.key(),
            expected_mint,
            ResourceManagerError::InvalidResourceMint
        );

        require_keys_eq!(
            ctx.accounts.recipient_token_account.mint,
            ctx.accounts.resource_mint.key(),
            ResourceManagerError::InvalidRecipientTokenAccount
        );
        require_keys_eq!(
            ctx.accounts.recipient_token_account.owner,
            ctx.accounts.owner.key(),
            ResourceManagerError::InvalidRecipientTokenAccount
        );

        let signer_seeds: &[&[u8]] = &[GAME_CONFIG_SEED, &[ctx.accounts.game_config.bump]];
        let cpi_accounts = MintTo {
            mint: ctx.accounts.resource_mint.to_account_info(),
            to: ctx.accounts.recipient_token_account.to_account_info(),
            authority: ctx.accounts.game_config.to_account_info(),
        };
        let signer = [signer_seeds];
        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            &signer,
        );

        mint_to(cpi_context, amount)
    }
}

/// Accounts required to initialize the global game state and all mints.
#[derive(Accounts)]
pub struct InitializeGame<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        space = GameConfig::SPACE,
        seeds = [GAME_CONFIG_SEED],
        bump
    )]
    pub game_config: Account<'info, GameConfig>,
    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = game_config,
        mint::freeze_authority = game_config,
        mint::token_program = token_program,
        extensions::metadata_pointer::authority = game_config,
        extensions::metadata_pointer::metadata_address = wood_mint,
        extensions::permanent_delegate::delegate = game_config
    )]
    pub wood_mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = game_config,
        mint::freeze_authority = game_config,
        mint::token_program = token_program,
        extensions::metadata_pointer::authority = game_config,
        extensions::metadata_pointer::metadata_address = iron_mint,
        extensions::permanent_delegate::delegate = game_config
    )]
    pub iron_mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = game_config,
        mint::freeze_authority = game_config,
        mint::token_program = token_program,
        extensions::metadata_pointer::authority = game_config,
        extensions::metadata_pointer::metadata_address = gold_mint,
        extensions::permanent_delegate::delegate = game_config
    )]
    pub gold_mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = game_config,
        mint::freeze_authority = game_config,
        mint::token_program = token_program,
        extensions::metadata_pointer::authority = game_config,
        extensions::metadata_pointer::metadata_address = leather_mint,
        extensions::permanent_delegate::delegate = game_config
    )]
    pub leather_mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = game_config,
        mint::freeze_authority = game_config,
        mint::token_program = token_program,
        extensions::metadata_pointer::authority = game_config,
        extensions::metadata_pointer::metadata_address = stone_mint,
        extensions::permanent_delegate::delegate = game_config
    )]
    pub stone_mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = game_config,
        mint::freeze_authority = game_config,
        mint::token_program = token_program,
        extensions::metadata_pointer::authority = game_config,
        extensions::metadata_pointer::metadata_address = diamond_mint,
        extensions::permanent_delegate::delegate = game_config
    )]
    pub diamond_mint: InterfaceAccount<'info, Mint>,
    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = magic_token_authority,
        mint::freeze_authority = magic_token_authority,
        mint::token_program = token_program
    )]
    pub magic_token_mint: InterfaceAccount<'info, Mint>,
    /// CHECK: PDA authority validated by seeds and the configured magic token program.
    #[account(
        seeds = [MAGIC_TOKEN_AUTHORITY_SEED],
        bump,
        seeds::program = magic_token_program.key()
    )]
    pub magic_token_authority: UncheckedAccount<'info>,
    /// CHECK: Program id validated in the instruction handler.
    pub magic_token_program: UncheckedAccount<'info>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

/// Accounts required to mint one resource token to a player's ATA.
#[derive(Accounts)]
pub struct MintResource<'info> {
    pub caller_authority: Signer<'info>,
    #[account(
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump
    )]
    pub game_config: Account<'info, GameConfig>,
    /// CHECK: The player pubkey is enforced via recipient token-account owner checks.
    pub owner: UncheckedAccount<'info>,
    #[account(mut)]
    pub resource_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub recipient_token_account: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

/// Stores the immutable game-wide configuration and admin authority.
#[account]
pub struct GameConfig {
    pub admin: Pubkey,
    pub resource_mints: [Pubkey; RESOURCE_COUNT],
    pub magic_token_mint: Pubkey,
    pub item_prices: [u64; ITEM_COUNT],
    pub bump: u8,
}

impl GameConfig {
    /// Serialized account size including the Anchor discriminator.
    pub const SPACE: usize = 8 + 32 + (32 * RESOURCE_COUNT) + 32 + (8 * ITEM_COUNT) + 1;
}

/// Errors returned by the resource manager program.
#[error_code]
pub enum ResourceManagerError {
    #[msg("The supplied magic token program id is invalid.")]
    InvalidMagicTokenProgram,
    #[msg("Only an authorized game program may mint resources.")]
    UnauthorizedMintCaller,
    #[msg("The supplied mint does not match the requested resource kind.")]
    InvalidResourceMint,
    #[msg("The supplied token account does not match the owner or mint.")]
    InvalidRecipientTokenAccount,
}
