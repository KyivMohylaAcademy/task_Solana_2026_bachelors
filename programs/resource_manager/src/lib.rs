use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Burn, Mint, MintTo, TokenAccount, TokenInterface};

declare_id!("DFzD1Avp1xGYnbED7Qd9W5Swx6iRxjJ7gfwHxskh4Uwi");

pub const GAME_CONFIG_SEED: &[u8] = b"game_config";
pub const RESOURCE_MINT_AUTHORITY_SEED: &[u8] = b"resource_mint_authority";
pub const CALLER_AUTHORITY_SEED: &[u8] = b"caller_authority";
pub const ITEM_COUNT: usize = 4;
pub const RESOURCE_COUNT: usize = 6;

#[program]
pub mod resource_manager {
    use super::*;

    /// Initializes the global game configuration with pre-created resource and magic mints.
    pub fn initialize_game(
        ctx: Context<InitializeGame>,
        resource_mints: [Pubkey; RESOURCE_COUNT],
        magic_token_mint: Pubkey,
        item_prices: [u64; ITEM_COUNT],
    ) -> Result<()> {
        let game_config = &mut ctx.accounts.game_config;
        game_config.admin = ctx.accounts.admin.key();
        game_config.resource_mints = resource_mints;
        game_config.magic_token_mint = magic_token_mint;
        game_config.item_prices = item_prices;
        game_config.bump = ctx.bumps.game_config;
        Ok(())
    }

    /// Mints one of the configured resource tokens to a player token account.
    pub fn mint_resource(ctx: Context<MintResource>, resource_id: u8, amount: u64) -> Result<()> {
        let expected_caller_authority = Pubkey::find_program_address(
            &[CALLER_AUTHORITY_SEED],
            &ctx.accounts.caller_program.key(),
        )
        .0;
        require_keys_eq!(
            expected_caller_authority,
            ctx.accounts.caller_authority.key(),
            ResourceManagerError::InvalidCallerAuthority
        );
        require!(ctx.accounts.caller_authority.is_signer, ResourceManagerError::MissingCallerSignature);
        validate_resource_mint(&ctx.accounts.game_config, resource_id, ctx.accounts.resource_mint.key())?;

        let signer_seeds: &[&[u8]] = &[RESOURCE_MINT_AUTHORITY_SEED, &[ctx.bumps.resource_mint_authority]];
        let cpi_accounts = MintTo {
            mint: ctx.accounts.resource_mint.to_account_info(),
            to: ctx.accounts.destination_token_account.to_account_info(),
            authority: ctx.accounts.resource_mint_authority.to_account_info(),
        };
        let signer_binding = [signer_seeds];
        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            &signer_binding,
        );
        token_interface::mint_to(cpi_context, amount)
    }

    /// Burns player-owned resource tokens during crafting.
    pub fn burn_resource(ctx: Context<BurnResource>, resource_id: u8, amount: u64) -> Result<()> {
        let expected_caller_authority = Pubkey::find_program_address(
            &[CALLER_AUTHORITY_SEED],
            &ctx.accounts.caller_program.key(),
        )
        .0;
        require_keys_eq!(
            expected_caller_authority,
            ctx.accounts.caller_authority.key(),
            ResourceManagerError::InvalidCallerAuthority
        );
        require!(ctx.accounts.caller_authority.is_signer, ResourceManagerError::MissingCallerSignature);
        validate_resource_mint(&ctx.accounts.game_config, resource_id, ctx.accounts.resource_mint.key())?;
        require_keys_eq!(
            ctx.accounts.owner_resource_token_account.owner,
            ctx.accounts.owner.key(),
            ResourceManagerError::InvalidTokenOwner
        );
        require_keys_eq!(
            ctx.accounts.owner_resource_token_account.mint,
            ctx.accounts.resource_mint.key(),
            ResourceManagerError::InvalidResourceMint
        );

        let cpi_accounts = Burn {
            mint: ctx.accounts.resource_mint.to_account_info(),
            from: ctx.accounts.owner_resource_token_account.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        };
        let cpi_context = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        token_interface::burn(cpi_context, amount)
    }
}

fn validate_resource_mint(config: &GameConfig, resource_id: u8, mint: Pubkey) -> Result<()> {
    let mint_index = usize::from(resource_id);
    require!(mint_index < RESOURCE_COUNT, ResourceManagerError::InvalidResourceId);
    require_keys_eq!(config.resource_mints[mint_index], mint, ResourceManagerError::InvalidResourceMint);
    Ok(())
}

/// Global configuration shared by the rest of the game programs.
#[account]
pub struct GameConfig {
    pub admin: Pubkey,
    pub resource_mints: [Pubkey; RESOURCE_COUNT],
    pub magic_token_mint: Pubkey,
    pub item_prices: [u64; ITEM_COUNT],
    pub bump: u8,
}

impl GameConfig {
    pub const SPACE: usize = 32 + (32 * RESOURCE_COUNT) + 32 + (8 * ITEM_COUNT) + 1;
}

#[derive(Accounts)]
pub struct InitializeGame<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        seeds = [GAME_CONFIG_SEED],
        bump,
        space = 8 + GameConfig::SPACE
    )]
    pub game_config: Account<'info, GameConfig>,
    #[account(
        seeds = [RESOURCE_MINT_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: PDA signer used as Token-2022 mint authority.
    pub resource_mint_authority: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MintResource<'info> {
    pub game_config: Account<'info, GameConfig>,
    #[account(executable)]
    /// CHECK: Executable program whose PDA is allowed to call this instruction.
    pub caller_program: UncheckedAccount<'info>,
    /// CHECK: PDA signer derived by the calling program.
    pub caller_authority: UncheckedAccount<'info>,
    #[account(
        seeds = [RESOURCE_MINT_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: PDA signer used as mint authority for every resource mint.
    pub resource_mint_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub resource_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub destination_token_account: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct BurnResource<'info> {
    pub owner: Signer<'info>,
    pub game_config: Account<'info, GameConfig>,
    #[account(executable)]
    /// CHECK: Executable program whose PDA is allowed to call this instruction.
    pub caller_program: UncheckedAccount<'info>,
    /// CHECK: PDA signer derived by the calling program.
    pub caller_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub resource_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub owner_resource_token_account: InterfaceAccount<'info, TokenAccount>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[error_code]
pub enum ResourceManagerError {
    #[msg("Only an approved caller PDA may access this instruction.")]
    InvalidCallerAuthority,
    #[msg("The caller PDA must be a signer.")]
    MissingCallerSignature,
    #[msg("Invalid resource id.")]
    InvalidResourceId,
    #[msg("The supplied mint does not match the configured resource mint.")]
    InvalidResourceMint,
    #[msg("The token account owner does not match the expected player.")]
    InvalidTokenOwner,
}
