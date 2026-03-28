use anchor_lang::prelude::*;
use anchor_lang::solana_program::hash::hash;
use anchor_spl::token_2022::Token2022;
use resource_manager::cpi::accounts::MintResource;
use resource_manager::program::ResourceManager;
use resource_manager::state::RESOURCE_COUNT;

use crate::errors::SearchError;
use crate::state::*;

/// Спрощене локальне представлення `GameConfig` для читання зовнішнього акаунта.
#[derive(AnchorDeserialize, Clone)]
struct ExternalGameConfig {
    pub admin: Pubkey,
    pub resource_mints: [Pubkey; 6],
    pub magic_token_mint: Pubkey,
    pub item_prices: [u64; 4],
    pub bump: u8,
}

/// Завантажує та перевіряє акаунт конфігурації гри з `resource_manager`.
fn load_game_config(account: &AccountInfo<'_>) -> Result<ExternalGameConfig> {
    require_keys_eq!(
        *account.owner,
        resource_manager::ID,
        SearchError::InvalidGameConfig
    );
    let data = account.try_borrow_data()?;
    require!(data.len() >= 8, SearchError::InvalidGameConfig);
    ExternalGameConfig::try_from_slice(&data[8..])
        .map_err(|_| error!(SearchError::InvalidGameConfig))
}

/// Виконує пошук ресурсів для гравця.
/// Генерує три псевдовипадкові ресурси та мінтить їх на акаунти гравця.
/// Між двома пошуками обов'язково витримується ончейн-кулдаун.
pub fn handler<'info>(ctx: Context<'_, '_, '_, 'info, SearchResources<'info>>) -> Result<()> {
    let game_config = load_game_config(&ctx.accounts.game_config.to_account_info())?;
    let clock = Clock::get()?;
    let player = &mut ctx.accounts.player;
    require!(
        ctx.remaining_accounts.len() == RESOURCE_COUNT * 2,
        SearchError::InvalidRemainingAccounts
    );

    // Перевіряємо, що кулдаун завершився.
    let elapsed = clock.unix_timestamp - player.last_search_timestamp;
    require!(elapsed >= SEARCH_COOLDOWN, SearchError::CooldownNotExpired);

    // Будуємо псевдовипадкове зерно на основі ончейн-даних і стану гравця.
    let seed_data = [
        clock.slot.to_le_bytes().as_ref(),
        clock.unix_timestamp.to_le_bytes().as_ref(),
        ctx.accounts.owner.key().as_ref(),
        player.last_search_timestamp.to_le_bytes().as_ref(),
    ]
    .concat();
    let hash_result = hash(&seed_data);
    let hash_bytes = hash_result.to_bytes();

    // `remaining_accounts`: `[resource_mint_0..5, token_account_0..5]`.
    for i in 0..RESOURCES_PER_SEARCH {
        let resource_id = (hash_bytes[i] % RESOURCE_COUNT as u8) as usize;

        let resource_mint = ctx.remaining_accounts[resource_id].clone();
        let token_account = ctx.remaining_accounts[RESOURCE_COUNT + resource_id].clone();
        require_keys_eq!(
            resource_mint.key(),
            game_config.resource_mints[resource_id],
            SearchError::InvalidRemainingAccounts
        );

        // Викликаємо `resource_manager::mint_resource` для кожного знайденого ресурсу.
        let cpi_accounts = MintResource {
            owner: ctx.accounts.owner.to_account_info(),
            game_config: ctx.accounts.game_config.to_account_info(),
            resource_mint: resource_mint.clone(),
            token_account: token_account.clone(),
            mint_authority: ctx.accounts.mint_authority.to_account_info(),
            search_authority: ctx.accounts.search_authority.to_account_info(),
            token_program: ctx.accounts.token_program.to_account_info(),
        };

        let signer_seeds: &[&[u8]] = &[SEARCH_AUTHORITY_SEED, &[ctx.bumps.search_authority]];
        let signer_binding = [signer_seeds];
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.resource_manager_program.to_account_info(),
            cpi_accounts,
            &signer_binding,
        );

        resource_manager::cpi::mint_resource(cpi_ctx, resource_id as u8, 1)?;
    }

    // Оновлюємо час останнього успішного пошуку.
    player.last_search_timestamp = clock.unix_timestamp;

    msg!("Search completed! Found {} resources", RESOURCES_PER_SEARCH);
    Ok(())
}

/// Акаунти інструкції `search_resources`.
#[derive(Accounts)]
pub struct SearchResources<'info> {
    /// Гравець, який підписує транзакцію пошуку.
    #[account(mut)]
    pub owner: Signer<'info>,

    /// PDA гравця, який зберігає кулдаун пошуку.
    #[account(
        mut,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump = player.bump,
        has_one = owner @ SearchError::Unauthorized
    )]
    pub player: Account<'info, Player>,

    /// CHECK: Акаунт конфігурації гри, валідність якого перевіряється в обробнику.
    pub game_config: UncheckedAccount<'info>,

    /// CHECK: PDA `mint_authority` з програми `resource_manager`.
    pub mint_authority: UncheckedAccount<'info>,

    /// CHECK: PDA signer цієї програми, який авторизує мінт ресурсів через CPI.
    #[account(
        seeds = [SEARCH_AUTHORITY_SEED],
        bump
    )]
    pub search_authority: UncheckedAccount<'info>,

    /// Програма `resource_manager`, яка виконує реальний мінт ресурсів.
    pub resource_manager_program: Program<'info, ResourceManager>,

    /// Програма Token-2022.
    pub token_program: Program<'info, Token2022>,
}
