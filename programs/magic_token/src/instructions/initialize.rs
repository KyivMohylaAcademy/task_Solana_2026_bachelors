use anchor_lang::prelude::*;
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::{program::invoke, program::invoke_signed, system_instruction};
use sha2::{Digest, Sha256};
use anchor_spl::token_2022::Token2022;
use spl_token_metadata_interface::state::TokenMetadata;
use std::convert::TryInto;

/// Обчислює Anchor discriminator для ручного виклику інструкції іншої програми.
fn anchor_discriminator(name: &str) -> [u8; 8] {
    let digest = Sha256::digest(format!("global:{name}").as_bytes());
    let mut discriminator = [0u8; 8];
    discriminator.copy_from_slice(&digest[..8]);
    discriminator
}

/// Ініціалізує mint `MagicToken` як Token-2022 з розширенням `MetadataPointer`.
pub fn handler(ctx: Context<InitializeMagicToken>) -> Result<()> {
    let metadata = TokenMetadata {
        name: "MagicToken".to_string(),
        symbol: "MAGIC".to_string(),
        uri: "https://example.com/cossack-business/magic-token.json".to_string(),
        mint: ctx.accounts.magic_mint.key(),
        update_authority: Some(ctx.accounts.admin.key()).try_into()?,
        additional_metadata: vec![],
    };

    let base_mint_len = spl_token_2022::extension::ExtensionType::try_calculate_account_len::<
        spl_token_2022::state::Mint,
    >(&[spl_token_2022::extension::ExtensionType::MetadataPointer])?;
    let final_mint_len = base_mint_len + metadata.tlv_size_of()?;
    let lamports = Rent::get()?.minimum_balance(final_mint_len);
    let mint_seeds: &[&[u8]] = &[b"magic_mint", &[ctx.bumps.magic_mint]];
    let magic_authority = ctx.accounts.magic_authority.key();

    invoke_signed(
        &system_instruction::create_account(
            &ctx.accounts.admin.key(),
            &ctx.accounts.magic_mint.key(),
            lamports,
            base_mint_len as u64,
            &ctx.accounts.token_program.key(),
        ),
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.magic_mint.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        &[mint_seeds],
    )?;

    invoke(
        &spl_token_2022::extension::metadata_pointer::instruction::initialize(
            &ctx.accounts.token_program.key(),
            &ctx.accounts.magic_mint.key(),
            Some(ctx.accounts.admin.key()),
            Some(ctx.accounts.magic_mint.key()),
        )?,
        &[
            ctx.accounts.magic_mint.to_account_info(),
            ctx.accounts.token_program.to_account_info(),
        ],
    )?;

    invoke(
        &spl_token_2022::instruction::initialize_mint2(
            &ctx.accounts.token_program.key(),
            &ctx.accounts.magic_mint.key(),
            &magic_authority,
            Some(&magic_authority),
            0,
        )?,
        &[
            ctx.accounts.magic_mint.to_account_info(),
            ctx.accounts.token_program.to_account_info(),
        ],
    )?;

    invoke_signed(
        &spl_token_metadata_interface::instruction::initialize(
            &ctx.accounts.token_program.key(),
            &ctx.accounts.magic_mint.key(),
            &ctx.accounts.admin.key(),
            &ctx.accounts.magic_mint.key(),
            &magic_authority,
            metadata.name,
            metadata.symbol,
            metadata.uri,
        ),
        &[
            ctx.accounts.magic_mint.to_account_info(),
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.magic_mint.to_account_info(),
            ctx.accounts.magic_authority.to_account_info(),
            ctx.accounts.token_program.to_account_info(),
        ],
        &[&[b"magic_authority", &[ctx.bumps.magic_authority]]],
    )?;

    let set_magic_token_mint_instruction = Instruction {
        program_id: resource_manager::ID,
        accounts: vec![
            AccountMeta::new(ctx.accounts.admin.key(), true),
            AccountMeta::new(ctx.accounts.game_config.key(), false),
            AccountMeta::new_readonly(ctx.accounts.magic_mint.key(), false),
        ],
        data: anchor_discriminator("set_magic_token_mint").to_vec(),
    };
    invoke(
        &set_magic_token_mint_instruction,
        &[
            ctx.accounts.admin.to_account_info(),
            ctx.accounts.game_config.to_account_info(),
            ctx.accounts.magic_mint.to_account_info(),
            ctx.accounts.resource_manager_program.to_account_info(),
        ],
    )?;

    Ok(())
}

/// Акаунти інструкції `initialize_magic_token`.
#[derive(Accounts)]
pub struct InitializeMagicToken<'info> {
    /// Адміністратор гри, який створює mint і підписує виклик.
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(mut)]
    /// CHECK: Акаунт перевіряє `resource_manager` під час CPI.
    pub game_config: UncheckedAccount<'info>,

    /// CHECK: Створюється вручну як акаунт mint SPL Token-2022.
    #[account(
        mut,
        seeds = [b"magic_mint"],
        bump
    )]
    pub magic_mint: UncheckedAccount<'info>,

    /// CHECK: PDA з правом мінту `MagicToken`.
    #[account(
        seeds = [b"magic_authority"],
        bump
    )]
    pub magic_authority: UncheckedAccount<'info>,

    /// Програма SPL Token-2022.
    pub token_program: Program<'info, Token2022>,
    /// CHECK: Канонічна адреса програми `resource_manager`.
    #[account(address = resource_manager::ID)]
    pub resource_manager_program: UncheckedAccount<'info>,
    /// Системна програма для створення акаунта mint.
    pub system_program: Program<'info, System>,
}
