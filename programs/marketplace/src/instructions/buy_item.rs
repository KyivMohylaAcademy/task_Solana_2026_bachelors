use anchor_lang::prelude::*;
use anchor_lang::solana_program::{
    instruction::{AccountMeta, Instruction},
    program::invoke_signed,
};
use anchor_spl::token::{self, CloseAccount, Mint, Token, TokenAccount};
use anchor_spl::token_2022::Token2022;
use magic_token::cpi::accounts::MintMagicToken;
use magic_token::program::MagicToken;
use sha2::{Digest, Sha256};

use crate::errors::MarketplaceError;
use crate::state::*;

/// Локальна копія `GameConfig` для читання зовнішнього акаунта
/// з програми `resource_manager`.
#[allow(dead_code)]
#[derive(AnchorDeserialize, Clone)]
struct ExternalGameConfig {
    pub admin: Pubkey,
    pub resource_mints: [Pubkey; 6],
    pub magic_token_mint: Pubkey,
    pub item_prices: [u64; 4],
    pub bump: u8,
}

/// Зчитує та перевіряє акаунт конфігурації гри з `resource_manager`.
fn load_game_config(account: &AccountInfo<'_>) -> Result<ExternalGameConfig> {
    require_keys_eq!(
        *account.owner,
        resource_manager::ID,
        MarketplaceError::InvalidGameConfig
    );
    let data = account.try_borrow_data()?;
    require!(data.len() >= 8, MarketplaceError::InvalidGameConfig);
    ExternalGameConfig::try_from_slice(&data[8..])
        .map_err(|_| error!(MarketplaceError::InvalidGameConfig))
}

/// Обчислює Anchor discriminator для ручного CPI-виклику.
fn anchor_discriminator(name: &str) -> [u8; 8] {
    let digest = Sha256::digest(format!("global:{name}").as_bytes());
    let mut discriminator = [0u8; 8];
    discriminator.copy_from_slice(&digest[..8]);
    discriminator
}

/// Завершує продаж на маркетплейсі.
/// Предмет спалюється, а продавець отримує `MagicToken` у розмірі ціни лістингу.
pub fn handler(ctx: Context<BuyItem>) -> Result<()> {
    let game_config = load_game_config(&ctx.accounts.game_config.to_account_info())?;
    require_keys_eq!(
        ctx.accounts.magic_mint.key(),
        game_config.magic_token_mint,
        MarketplaceError::InvalidMagicMint
    );

    let signer_seeds: &[&[u8]] = &[
        MARKETPLACE_AUTHORITY_SEED,
        &[ctx.bumps.marketplace_authority],
    ];

    let burn_item_instruction = Instruction {
        program_id: item_nft::ID,
        accounts: vec![
            AccountMeta::new(ctx.accounts.seller.key(), false),
            AccountMeta::new_readonly(ctx.accounts.marketplace_authority.key(), true),
            AccountMeta::new(ctx.accounts.nft_mint.key(), false),
            AccountMeta::new(ctx.accounts.escrow_nft_account.key(), false),
            AccountMeta::new(ctx.accounts.metadata_account.key(), false),
            AccountMeta::new(ctx.accounts.master_edition.key(), false),
            AccountMeta::new(ctx.accounts.item_metadata.key(), false),
            AccountMeta::new_readonly(ctx.accounts.mpl_token_metadata_program.key(), false),
            AccountMeta::new_readonly(ctx.accounts.sysvar_instructions.key(), false),
            AccountMeta::new_readonly(ctx.accounts.token_program.key(), false),
            AccountMeta::new_readonly(ctx.accounts.system_program.key(), false),
        ],
        data: anchor_discriminator("burn_item").to_vec(),
    };
    let burn_item_accounts = [
        ctx.accounts.seller.to_account_info(),
        ctx.accounts.marketplace_authority.to_account_info(),
        ctx.accounts.nft_mint.to_account_info(),
        ctx.accounts.escrow_nft_account.to_account_info(),
        ctx.accounts.metadata_account.to_account_info(),
        ctx.accounts.master_edition.to_account_info(),
        ctx.accounts.item_metadata.to_account_info(),
        ctx.accounts.mpl_token_metadata_program.to_account_info(),
        ctx.accounts.sysvar_instructions.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        ctx.accounts.system_program.to_account_info(),
        ctx.accounts.item_nft_program.to_account_info(),
    ];
    invoke_signed(&burn_item_instruction, &burn_item_accounts, &[signer_seeds])?;

    let mint_cpi_accounts = MintMagicToken {
        magic_mint: ctx.accounts.magic_mint.to_account_info(),
        token_account: ctx.accounts.seller_magic_account.to_account_info(),
        magic_authority: ctx.accounts.magic_authority.to_account_info(),
        marketplace_authority: ctx.accounts.marketplace_authority.to_account_info(),
        token_program: ctx.accounts.token_2022_program.to_account_info(),
    };
    let mint_signer_binding = [signer_seeds];
    let mint_cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.magic_token_program.to_account_info(),
        mint_cpi_accounts,
        &mint_signer_binding,
    );
    magic_token::cpi::mint_magic_token(mint_cpi_ctx, ctx.accounts.listing.price)?;

    token::close_account(CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        CloseAccount {
            account: ctx.accounts.escrow_nft_account.to_account_info(),
            destination: ctx.accounts.seller.to_account_info(),
            authority: ctx.accounts.marketplace_authority.to_account_info(),
        },
        &[signer_seeds],
    ))?;

    Ok(())
}

/// Акаунти інструкції `buy_item`.
#[derive(Accounts)]
pub struct BuyItem<'info> {
    /// Покупець, який підписує транзакцію завершення продажу.
    #[account(mut)]
    pub buyer: Signer<'info>,

    /// CHECK: Акаунт звіряється з полем `seller` у лістингу.
    #[account(mut, constraint = seller.key() == listing.seller)]
    pub seller: UncheckedAccount<'info>,

    /// CHECK: Акаунт перевіряється в обробнику через owner програми `resource_manager`.
    pub game_config: UncheckedAccount<'info>,
    /// Mint NFT-предмета, продаж якого завершується.
    #[account(mut)]
    pub nft_mint: Account<'info, Mint>,

    /// Лістинг, який закривається після завершення продажу.
    #[account(
        mut,
        close = seller,
        seeds = [LISTING_SEED, nft_mint.key().as_ref()],
        bump = listing.bump,
        constraint = listing.nft_mint == nft_mint.key()
    )]
    pub listing: Account<'info, Listing>,

    /// CHECK: PDA маркетплейсу.
    #[account(
        seeds = [MARKETPLACE_AUTHORITY_SEED],
        bump
    )]
    pub marketplace_authority: UncheckedAccount<'info>,

    /// Escrow-акаунт, з якого предмет спалюється під час продажу.
    #[account(
        mut,
        constraint = escrow_nft_account.mint == nft_mint.key(),
        constraint = escrow_nft_account.owner == marketplace_authority.key(),
        constraint = escrow_nft_account.amount == 1,
    )]
    pub escrow_nft_account: Account<'info, TokenAccount>,

    /// CHECK: Токен-акаунт продавця для отримання `MagicToken`.
    #[account(mut)]
    pub seller_magic_account: UncheckedAccount<'info>,

    /// CHECK: Mint `MagicToken`, який додатково звіряється з `GameConfig`.
    #[account(mut)]
    pub magic_mint: UncheckedAccount<'info>,

    /// CHECK: PDA програми `magic_token`.
    #[account(
        seeds = [b"magic_authority"],
        bump,
        seeds::program = magic_token::ID
    )]
    pub magic_authority: UncheckedAccount<'info>,

    /// CHECK: Деривація PDA перевіряється тут, а вміст додатково валідує `item_nft`.
    #[account(
        mut,
        seeds = [item_nft::state::ITEM_METADATA_SEED, nft_mint.key().as_ref()],
        bump,
        seeds::program = item_nft::ID,
    )]
    pub item_metadata: UncheckedAccount<'info>,

    /// CHECK: Валідність перевіряє програма `item_nft`.
    #[account(mut)]
    pub metadata_account: UncheckedAccount<'info>,

    /// CHECK: Валідність перевіряє програма `item_nft`.
    #[account(mut)]
    pub master_edition: UncheckedAccount<'info>,

    /// CHECK: Канонічна адреса програми `item_nft`.
    #[account(address = item_nft::ID)]
    pub item_nft_program: UncheckedAccount<'info>,
    /// Програма `magic_token`, яка мінтить винагороду продавцю.
    pub magic_token_program: Program<'info, MagicToken>,

    /// CHECK: Канонічна адреса програми Metaplex Token Metadata.
    #[account(address = mpl_token_metadata::ID)]
    pub mpl_token_metadata_program: UncheckedAccount<'info>,

    /// CHECK: Sysvar instructions, який Metaplex використовує під час burn CPI.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::id())]
    pub sysvar_instructions: UncheckedAccount<'info>,

    /// Програма SPL Token для закриття escrow-акаунта NFT.
    pub token_program: Program<'info, Token>,
    /// Програма SPL Token-2022 для мінту `MagicToken`.
    pub token_2022_program: Program<'info, Token2022>,
    /// Системна програма для CPI, які потребують створення або закриття акаунтів.
    pub system_program: Program<'info, System>,
}
