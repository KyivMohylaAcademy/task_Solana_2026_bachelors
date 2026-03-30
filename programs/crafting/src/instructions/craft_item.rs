use anchor_lang::prelude::*;
use anchor_lang::solana_program::{instruction::Instruction, program::invoke_signed};
use anchor_lang::{InstructionData, ToAccountMetas};
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::Token;
use anchor_spl::token_2022::Token2022;
use item_nft::accounts as item_nft_accounts;
use item_nft::instruction as item_nft_instruction;
use resource_manager::cpi::accounts::BurnResource;
use resource_manager::program::ResourceManager;
use resource_manager::state::RESOURCE_COUNT;

use crate::errors::CraftingError;
use crate::recipes::{RECIPES, RECIPE_COUNT};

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
        CraftingError::InvalidGameConfig
    );
    let data = account.try_borrow_data()?;
    require!(data.len() >= 8, CraftingError::InvalidGameConfig);
    ExternalGameConfig::try_from_slice(&data[8..])
        .map_err(|_| error!(CraftingError::InvalidGameConfig))
}

/// Виконує крафт предмета: спалює ресурси за рецептом і мінтить NFT.
/// Очікуваний порядок `remaining_accounts`:
/// `[0..6]` mint ресурсів,
/// `[6..12]` токен-акаунти гравця для ресурсів,
/// `[12]` новий mint NFT,
/// `[13]` ATA гравця для NFT,
/// `[14]` PDA `ItemMetadata`,
/// `[15]` PDA metadata Metaplex,
/// `[16]` PDA master edition Metaplex.
pub fn handler<'info>(
    ctx: Context<'_, '_, '_, 'info, CraftItem<'info>>,
    item_type: u8,
) -> Result<()> {
    let game_config = load_game_config(&ctx.accounts.game_config.to_account_info())?;
    require!(
        (item_type as usize) < RECIPE_COUNT,
        CraftingError::InvalidItemType
    );
    require!(
        ctx.remaining_accounts.len() == RESOURCE_COUNT * 2 + 5,
        CraftingError::InvalidRemainingAccounts
    );

    let recipe = RECIPES[item_type as usize];
    let signer_seeds: &[&[u8]] = &[b"crafting_authority", &[ctx.bumps.crafting_authority]];

    for resource_id in 0..RESOURCE_COUNT {
        let amount = recipe[resource_id];
        if amount == 0 {
            continue;
        }

        let resource_mint = ctx.remaining_accounts[resource_id].clone();
        let token_account = ctx.remaining_accounts[RESOURCE_COUNT + resource_id].clone();
        require_keys_eq!(
            resource_mint.key(),
            game_config.resource_mints[resource_id],
            CraftingError::InvalidRemainingAccounts
        );

        {
            let token_account_data = token_account.try_borrow_data()?;
            let token_state =
                anchor_spl::token_2022::spl_token_2022::extension::StateWithExtensions::<
                    anchor_spl::token_2022::spl_token_2022::state::Account,
                >::unpack(&token_account_data)
                .map_err(|_| error!(CraftingError::InvalidRemainingAccounts))?;
            require_keys_eq!(
                token_state.base.mint,
                resource_mint.key(),
                CraftingError::InvalidRemainingAccounts
            );
            require_keys_eq!(
                token_state.base.owner,
                ctx.accounts.owner.key(),
                CraftingError::InvalidRemainingAccounts
            );
            require!(
                token_state.base.amount >= amount,
                CraftingError::InsufficientResources
            );
        }

        let cpi_accounts = BurnResource {
            owner: ctx.accounts.owner.to_account_info(),
            game_config: ctx.accounts.game_config.to_account_info(),
            resource_mint: resource_mint.clone(),
            token_account: token_account.clone(),
            crafting_authority: ctx.accounts.crafting_authority.to_account_info(),
            token_program: ctx.accounts.token_2022_program.to_account_info(),
        };
        let signer_binding = [signer_seeds];
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.resource_manager_program.to_account_info(),
            cpi_accounts,
            &signer_binding,
        );
        resource_manager::cpi::burn_resource(cpi_ctx, resource_id as u8, amount)?;
    }

    let nft_mint = ctx.remaining_accounts[12].clone();
    let nft_token_account = ctx.remaining_accounts[13].clone();
    let item_metadata = ctx.remaining_accounts[14].clone();
    let metadata_account = ctx.remaining_accounts[15].clone();
    let master_edition = ctx.remaining_accounts[16].clone();

    let mint_item_instruction = Instruction {
        program_id: item_nft::ID,
        accounts: item_nft_accounts::MintItem {
            payer: ctx.accounts.owner.key(),
            owner: ctx.accounts.owner.key(),
            crafting_authority: ctx.accounts.crafting_authority.key(),
            nft_mint: nft_mint.key(),
            nft_token_account: nft_token_account.key(),
            nft_authority: ctx.accounts.nft_authority.key(),
            item_metadata: item_metadata.key(),
            metadata_account: metadata_account.key(),
            master_edition: master_edition.key(),
            mpl_token_metadata_program: ctx.accounts.mpl_token_metadata_program.key(),
            token_program: ctx.accounts.token_program.key(),
            associated_token_program: ctx.accounts.associated_token_program.key(),
            system_program: ctx.accounts.system_program.key(),
            rent: ctx.accounts.rent.key(),
        }
        .to_account_metas(None),
        data: item_nft_instruction::MintItem { item_type }.data(),
    };
    let mint_item_accounts = [
        ctx.accounts.owner.to_account_info(),
        ctx.accounts.owner.to_account_info(),
        ctx.accounts.crafting_authority.to_account_info(),
        nft_mint.clone(),
        nft_token_account.clone(),
        ctx.accounts.nft_authority.to_account_info(),
        item_metadata.clone(),
        metadata_account.clone(),
        master_edition.clone(),
        ctx.accounts.mpl_token_metadata_program.to_account_info(),
        ctx.accounts.token_program.to_account_info(),
        ctx.accounts.associated_token_program.to_account_info(),
        ctx.accounts.system_program.to_account_info(),
        ctx.accounts.rent.to_account_info(),
        ctx.accounts.item_nft_program.to_account_info(),
    ];
    invoke_signed(&mint_item_instruction, &mint_item_accounts, &[signer_seeds])?;

    msg!("Crafted item type {}", item_type);
    Ok(())
}

/// Акаунти інструкції `craft_item`.
#[derive(Accounts)]
#[instruction(item_type: u8)]
pub struct CraftItem<'info> {
    /// Гравець, який підписує транзакцію крафту.
    #[account(mut)]
    pub owner: Signer<'info>,

    /// CHECK: Акаунт перевіряється в обробнику через owner програми `resource_manager`.
    pub game_config: UncheckedAccount<'info>,

    /// CHECK: PDA-підписант програми крафту.
    #[account(
        seeds = [b"crafting_authority"],
        bump
    )]
    pub crafting_authority: UncheckedAccount<'info>,

    /// CHECK: PDA-підписант програми `item_nft`.
    #[account(
        seeds = [b"nft_authority"],
        bump,
        seeds::program = item_nft::ID
    )]
    pub nft_authority: UncheckedAccount<'info>,

    /// Програма `resource_manager`, яка спалює ресурси через CPI.
    pub resource_manager_program: Program<'info, ResourceManager>,
    /// CHECK: Канонічна адреса програми `item_nft`.
    #[account(address = item_nft::ID)]
    pub item_nft_program: UncheckedAccount<'info>,
    /// Програма SPL Token-2022 для операцій із ресурсами.
    pub token_2022_program: Program<'info, Token2022>,
    /// Програма SPL Token для операцій із NFT.
    pub token_program: Program<'info, Token>,
    /// Програма ATA для створення NFT-акаунта гравця.
    pub associated_token_program: Program<'info, AssociatedToken>,

    /// CHECK: Канонічна адреса програми Metaplex Token Metadata.
    #[account(address = mpl_token_metadata::ID)]
    pub mpl_token_metadata_program: UncheckedAccount<'info>,

    /// Системна програма для створення нових акаунтів.
    pub system_program: Program<'info, System>,
    /// `Rent` sysvar, який використовує Metaplex під час створення NFT.
    pub rent: Sysvar<'info, Rent>,
}
