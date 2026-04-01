use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};
use item_nft::{
    self,
    cpi::accounts::CreateItem,
    program::ItemNft,
    CALLER_AUTHORITY_SEED as ITEM_CALLER_AUTHORITY_SEED,
    ITEM_MINT_AUTHORITY_SEED,
};
use resource_manager::{
    self,
    cpi::accounts::BurnResource,
    program::ResourceManager,
    CALLER_AUTHORITY_SEED as RESOURCE_CALLER_AUTHORITY_SEED,
    GAME_CONFIG_SEED,
    GameConfig,
};

declare_id!("6HaaK9iTiaNnMRBxZF2yKoMBBLXWeZGgYFsdC7PrzMGq");

#[program]
pub mod crafting {
    use super::*;

    /// Burns recipe resources and creates a unique item NFT.
    pub fn craft_item(ctx: Context<CraftItem>, item_type: u8) -> Result<()> {
        let recipe = recipe_for(item_type)?;

        if recipe[0] > 0 {
            burn_resource(
                &ctx.accounts.owner,
                &ctx.accounts.game_config,
                &ctx.accounts.crafting_program,
                &ctx.accounts.caller_authority,
                &ctx.accounts.resource_manager_program,
                &ctx.accounts.token_program,
                ctx.bumps.caller_authority,
                0,
                recipe[0],
                &ctx.accounts.wood_mint,
                &ctx.accounts.owner_wood_token_account,
            )?;
        }
        if recipe[1] > 0 {
            burn_resource(
                &ctx.accounts.owner,
                &ctx.accounts.game_config,
                &ctx.accounts.crafting_program,
                &ctx.accounts.caller_authority,
                &ctx.accounts.resource_manager_program,
                &ctx.accounts.token_program,
                ctx.bumps.caller_authority,
                1,
                recipe[1],
                &ctx.accounts.iron_mint,
                &ctx.accounts.owner_iron_token_account,
            )?;
        }
        if recipe[2] > 0 {
            burn_resource(
                &ctx.accounts.owner,
                &ctx.accounts.game_config,
                &ctx.accounts.crafting_program,
                &ctx.accounts.caller_authority,
                &ctx.accounts.resource_manager_program,
                &ctx.accounts.token_program,
                ctx.bumps.caller_authority,
                2,
                recipe[2],
                &ctx.accounts.gold_mint,
                &ctx.accounts.owner_gold_token_account,
            )?;
        }
        if recipe[3] > 0 {
            burn_resource(
                &ctx.accounts.owner,
                &ctx.accounts.game_config,
                &ctx.accounts.crafting_program,
                &ctx.accounts.caller_authority,
                &ctx.accounts.resource_manager_program,
                &ctx.accounts.token_program,
                ctx.bumps.caller_authority,
                3,
                recipe[3],
                &ctx.accounts.leather_mint,
                &ctx.accounts.owner_leather_token_account,
            )?;
        }
        if recipe[4] > 0 {
            burn_resource(
                &ctx.accounts.owner,
                &ctx.accounts.game_config,
                &ctx.accounts.crafting_program,
                &ctx.accounts.caller_authority,
                &ctx.accounts.resource_manager_program,
                &ctx.accounts.token_program,
                ctx.bumps.caller_authority,
                4,
                recipe[4],
                &ctx.accounts.stone_mint,
                &ctx.accounts.owner_stone_token_account,
            )?;
        }
        if recipe[5] > 0 {
            burn_resource(
                &ctx.accounts.owner,
                &ctx.accounts.game_config,
                &ctx.accounts.crafting_program,
                &ctx.accounts.caller_authority,
                &ctx.accounts.resource_manager_program,
                &ctx.accounts.token_program,
                ctx.bumps.caller_authority,
                5,
                recipe[5],
                &ctx.accounts.diamond_mint,
                &ctx.accounts.owner_diamond_token_account,
            )?;
        }

        let cpi_program = ctx.accounts.item_nft_program.to_account_info();
        let cpi_accounts = CreateItem {
            payer: ctx.accounts.owner.to_account_info(),
            owner: ctx.accounts.owner.to_account_info(),
            caller_program: ctx.accounts.crafting_program.to_account_info(),
            caller_authority: ctx.accounts.caller_authority.to_account_info(),
            item_mint_authority: ctx.accounts.item_mint_authority.to_account_info(),
            item_mint: ctx.accounts.item_mint.to_account_info(),
            owner_item_token_account: ctx.accounts.owner_item_token_account.to_account_info(),
            item_metadata: ctx.accounts.item_metadata.to_account_info(),
            token_program: ctx.accounts.token_program.to_account_info(),
            system_program: ctx.accounts.system_program.to_account_info(),
        };
        let signer_seeds: &[&[u8]] = &[ITEM_CALLER_AUTHORITY_SEED, &[ctx.bumps.caller_authority]];
        let signer_binding = [signer_seeds];
        let cpi_context = CpiContext::new_with_signer(cpi_program, cpi_accounts, &signer_binding);
        item_nft::cpi::create_item(cpi_context, item_type)
    }
}

fn burn_resource<'info>(
    owner: &Signer<'info>,
    game_config: &Account<'info, GameConfig>,
    crafting_program: &UncheckedAccount<'info>,
    caller_authority: &UncheckedAccount<'info>,
    resource_manager_program: &Program<'info, resource_manager::program::ResourceManager>,
    token_program: &Interface<'info, TokenInterface>,
    caller_authority_bump: u8,
    resource_id: u8,
    amount: u64,
    mint: &InterfaceAccount<'info, Mint>,
    token_account: &InterfaceAccount<'info, TokenAccount>,
) -> Result<()> {
    let cpi_program = resource_manager_program.to_account_info();
    let cpi_accounts = BurnResource {
        owner: owner.to_account_info(),
        game_config: game_config.to_account_info(),
        caller_program: crafting_program.to_account_info(),
        caller_authority: caller_authority.to_account_info(),
        resource_mint: mint.to_account_info(),
        owner_resource_token_account: token_account.to_account_info(),
        token_program: token_program.to_account_info(),
    };
    let signer_seeds: &[&[u8]] = &[RESOURCE_CALLER_AUTHORITY_SEED, &[caller_authority_bump]];
    let signer_binding = [signer_seeds];
    let cpi_context = CpiContext::new_with_signer(cpi_program, cpi_accounts, &signer_binding);
    resource_manager::cpi::burn_resource(cpi_context, resource_id, amount)
}

fn recipe_for(item_type: u8) -> Result<[u64; 6]> {
    match item_type {
        0 => Ok([1, 3, 0, 1, 0, 0]),
        1 => Ok([2, 0, 1, 0, 0, 1]),
        2 => Ok([0, 2, 1, 4, 0, 0]),
        3 => Ok([0, 4, 2, 0, 0, 2]),
        _ => err!(CraftingError::InvalidItemType),
    }
}

#[derive(Accounts)]
pub struct CraftItem<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        mut,
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump,
        seeds::program = resource_manager_program.key()
    )]
    pub game_config: Box<Account<'info, GameConfig>>,
    #[account(executable, address = crate::ID)]
    /// CHECK: Current program account used by CPI authorization.
    pub crafting_program: UncheckedAccount<'info>,
    #[account(
        seeds = [RESOURCE_CALLER_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: PDA signer derived from this program id.
    pub caller_authority: UncheckedAccount<'info>,
    #[account(
        seeds = [ITEM_MINT_AUTHORITY_SEED],
        bump,
        seeds::program = item_nft_program.key()
    )]
    /// CHECK: External PDA used as the item mint authority.
    pub item_mint_authority: UncheckedAccount<'info>,
    pub wood_mint: Box<InterfaceAccount<'info, Mint>>,
    pub iron_mint: Box<InterfaceAccount<'info, Mint>>,
    pub gold_mint: Box<InterfaceAccount<'info, Mint>>,
    pub leather_mint: Box<InterfaceAccount<'info, Mint>>,
    pub stone_mint: Box<InterfaceAccount<'info, Mint>>,
    pub diamond_mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(mut)]
    pub owner_wood_token_account: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub owner_iron_token_account: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub owner_gold_token_account: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub owner_leather_token_account: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub owner_stone_token_account: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub owner_diamond_token_account: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    pub item_mint: Box<InterfaceAccount<'info, Mint>>,
    pub owner_item_token_account: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(mut)]
    /// CHECK: Created inside the item_nft CPI.
    pub item_metadata: UncheckedAccount<'info>,
    pub resource_manager_program: Program<'info, ResourceManager>,
    pub item_nft_program: Program<'info, ItemNft>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[error_code]
pub enum CraftingError {
    #[msg("Invalid item type.")]
    InvalidItemType,
}
