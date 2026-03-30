use anchor_lang::prelude::*;
use anchor_lang::solana_program::{program::invoke, program::invoke_signed, system_instruction};
use anchor_spl::token_2022::Token2022;
use spl_token_metadata_interface::state::TokenMetadata;
use std::convert::TryInto;

use crate::errors::ResourceError;
use crate::state::*;

/// Ініціалізує PDA `GameConfig`.
/// Mint-акаунти ресурсів створюються окремими викликами `create_resource_mint`.
pub fn handle_initialize_game(ctx: Context<InitializeGame>, item_prices: [u64; 4]) -> Result<()> {
    let game_config = &mut ctx.accounts.game_config;
    game_config.admin = ctx.accounts.admin.key();
    game_config.item_prices = item_prices;
    game_config.bump = ctx.bumps.game_config;
    game_config.magic_token_mint = Pubkey::default();
    game_config.resource_mints = [Pubkey::default(); 6];

    msg!("GameConfig initialized, admin = {}", game_config.admin);
    Ok(())
}

/// Створює mint одного базового ресурсу.
/// Адреса mint виводиться з seeds `["resource_mint", resource_id]`.
/// Ролі `mint authority` і `freeze authority` виконує PDA `mint_authority`.
pub fn handle_create_resource_mint(
    ctx: Context<CreateResourceMint>,
    resource_id: u8,
) -> Result<()> {
    require!(
        (resource_id as usize) < RESOURCE_COUNT,
        ResourceError::InvalidResourceId
    );

    let game_config = &mut ctx.accounts.game_config;
    require_keys_eq!(
        game_config.admin,
        ctx.accounts.admin.key(),
        ResourceError::UnauthorizedAdmin
    );

    let mint_authority = ctx.accounts.mint_authority.key();
    let metadata = TokenMetadata {
        name: RESOURCE_NAMES[resource_id as usize].to_string(),
        symbol: RESOURCE_SYMBOLS[resource_id as usize].to_string(),
        uri: RESOURCE_URIS[resource_id as usize].to_string(),
        mint: ctx.accounts.resource_mint.key(),
        update_authority: Some(ctx.accounts.admin.key()).try_into()?,
        additional_metadata: vec![],
    };

    let base_mint_len = spl_token_2022::extension::ExtensionType::try_calculate_account_len::<
        spl_token_2022::state::Mint,
    >(&[spl_token_2022::extension::ExtensionType::MetadataPointer])?;
    let final_mint_len = base_mint_len + metadata.tlv_size_of()?;
    let lamports = Rent::get()?.minimum_balance(final_mint_len);
    let mint_seeds: &[&[u8]] = &[
        RESOURCE_MINT_SEED,
        &[resource_id],
        &[ctx.bumps.resource_mint],
    ];

    invoke_signed(
        &system_instruction::create_account(
            &ctx.accounts.admin.key(),
            &ctx.accounts.resource_mint.key(),
            lamports,
            base_mint_len as u64,
            &ctx.accounts.token_program.key(),
        ),
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.resource_mint.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[mint_seeds],
    )?;

    invoke(
        &spl_token_2022::extension::metadata_pointer::instruction::initialize(
            &ctx.accounts.token_program.key(),
            &ctx.accounts.resource_mint.key(),
            Some(ctx.accounts.admin.key()),
            Some(ctx.accounts.resource_mint.key()),
        )?,
        &[
            ctx.accounts.resource_mint.to_account_info(),
            ctx.accounts.token_program.to_account_info(),
        ],
    )?;

    invoke(
        &spl_token_2022::instruction::initialize_mint2(
            &ctx.accounts.token_program.key(),
            &ctx.accounts.resource_mint.key(),
            &mint_authority,
            Some(&mint_authority),
            0,
        )?,
        &[
            ctx.accounts.resource_mint.to_account_info(),
            ctx.accounts.token_program.to_account_info(),
        ],
    )?;

    invoke_signed(
        &spl_token_metadata_interface::instruction::initialize(
            &ctx.accounts.token_program.key(),
            &ctx.accounts.resource_mint.key(),
            &ctx.accounts.admin.key(),
            &ctx.accounts.resource_mint.key(),
            &mint_authority,
            metadata.name,
            metadata.symbol,
            metadata.uri,
        ),
        &[
            ctx.accounts.resource_mint.to_account_info(),
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.resource_mint.to_account_info(),
            ctx.accounts.mint_authority.to_account_info(),
            ctx.accounts.token_program.to_account_info(),
        ],
        &[&[MINT_AUTHORITY_SEED, &[ctx.bumps.mint_authority]]],
    )?;

    game_config.resource_mints[resource_id as usize] = ctx.accounts.resource_mint.key();

    msg!(
        "Resource mint created: {} (id={}) at {}",
        RESOURCE_NAMES[resource_id as usize],
        resource_id,
        ctx.accounts.resource_mint.key()
    );
    Ok(())
}

/// Реєструє mint `MagicToken` у глобальній конфігурації гри.
pub fn handle_set_magic_token_mint(ctx: Context<SetMagicTokenMint>) -> Result<()> {
    let game_config = &mut ctx.accounts.game_config;
    require_keys_eq!(
        game_config.admin,
        ctx.accounts.admin.key(),
        ResourceError::UnauthorizedAdmin
    );
    require!(
        game_config.magic_token_mint == Pubkey::default(),
        ResourceError::MagicTokenMintAlreadyRegistered
    );

    let mint_data = ctx.accounts.magic_mint.try_borrow_data()?;
    spl_token_2022::extension::StateWithExtensions::<spl_token_2022::state::Mint>::unpack(
        &mint_data,
    )?;

    game_config.magic_token_mint = ctx.accounts.magic_mint.key();
    Ok(())
}

/// Акаунти інструкції `initialize_game`.
#[derive(Accounts)]
pub struct InitializeGame<'info> {
    /// Адміністратор гри, який підписує транзакцію та оплачує створення акаунтів.
    #[account(mut)]
    pub admin: Signer<'info>,

    /// PDA з глобальною конфігурацією гри.
    #[account(
        init,
        payer = admin,
        space = 8 + GameConfig::INIT_SPACE,
        seeds = [GAME_CONFIG_SEED],
        bump
    )]
    pub game_config: Account<'info, GameConfig>,

    /// Системна програма, потрібна для створення акаунтів.
    pub system_program: Program<'info, System>,
}

/// Акаунти інструкції `create_resource_mint`.
#[derive(Accounts)]
#[instruction(resource_id: u8)]
pub struct CreateResourceMint<'info> {
    /// Адміністратор гри, який підписує транзакцію та оплачує створення mint.
    #[account(mut)]
    pub admin: Signer<'info>,

    /// PDA конфігурації гри; створювати mint може лише її адміністратор.
    #[account(
        mut,
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump,
        has_one = admin @ ResourceError::UnauthorizedAdmin,
    )]
    pub game_config: Account<'info, GameConfig>,

    /// CHECK: PDA mint базового ресурсу, який ініціалізується вручну як Token-2022 акаунт.
    #[account(
        mut,
        seeds = [RESOURCE_MINT_SEED, &[resource_id]],
        bump
    )]
    pub resource_mint: UncheckedAccount<'info>,

    /// CHECK: PDA з правом мінту всіх ресурсів.
    #[account(
        seeds = [MINT_AUTHORITY_SEED],
        bump
    )]
    pub mint_authority: UncheckedAccount<'info>,

    /// Програма SPL Token-2022.
    pub token_program: Program<'info, Token2022>,

    /// Системна програма, потрібна для створення акаунтів.
    pub system_program: Program<'info, System>,
}

/// Акаунти інструкції `set_magic_token_mint`.
#[derive(Accounts)]
pub struct SetMagicTokenMint<'info> {
    /// Адміністратор гри, який фіксує mint `MagicToken` у конфігурації.
    #[account(mut)]
    pub admin: Signer<'info>,

    /// PDA глобальної конфігурації гри.
    #[account(
        mut,
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump,
        has_one = admin @ ResourceError::UnauthorizedAdmin,
    )]
    pub game_config: Account<'info, GameConfig>,

    /// CHECK: В обробнику десеріалізується як mint SPL Token-2022.
    pub magic_mint: UncheckedAccount<'info>,
}
