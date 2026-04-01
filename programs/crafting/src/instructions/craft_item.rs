use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::TokenInterface,
};
use item_nft::cpi::accounts::MintItemNft;
use item_nft::program::ItemNft;
use resource_manager::cpi::accounts::BurnResource;
use resource_manager::program::ResourceManager;
use resource_manager::state::GameConfig;

use crate::errors::CraftingError;
use crate::state::recipes::get_recipe;

pub fn craft_item_handler(
    ctx: Context<CraftItem>,
    item_type: u8,
    item_nonce: u64,
) -> Result<()> {
    let recipe = get_recipe(item_type).ok_or(CraftingError::InvalidItemType)?;

    //burn required resources
    for (resource_type, amount) in recipe.iter().enumerate() {
        if *amount == 0 {
            continue;
        }

        let resource_mint = match resource_type {
            0 => ctx.accounts.wood_mint.to_account_info(),
            1 => ctx.accounts.iron_mint.to_account_info(),
            2 => ctx.accounts.gold_mint.to_account_info(),
            3 => ctx.accounts.leather_mint.to_account_info(),
            4 => ctx.accounts.stone_mint.to_account_info(),
            5 => ctx.accounts.diamond_mint.to_account_info(),
            _ => return err!(CraftingError::InvalidItemType),
        };

        let owner_resource_ata = match resource_type {
            0 => ctx.accounts.owner_wood_ata.to_account_info(),
            1 => ctx.accounts.owner_iron_ata.to_account_info(),
            2 => ctx.accounts.owner_gold_ata.to_account_info(),
            3 => ctx.accounts.owner_leather_ata.to_account_info(),
            4 => ctx.accounts.owner_stone_ata.to_account_info(),
            5 => ctx.accounts.owner_diamond_ata.to_account_info(),
            _ => return err!(CraftingError::InvalidItemType),
        };

        let burn_cpi_accounts = BurnResource {
            game_config: ctx.accounts.game_config.to_account_info(),
            owner: ctx.accounts.owner.to_account_info(),
            resource_mint,
            owner_resource_ata,
            token_program: ctx.accounts.token_program.to_account_info(),
        };

        let burn_cpi_ctx = CpiContext::new(
            ctx.accounts.resource_manager_program.to_account_info(),
            burn_cpi_accounts,
        );

        resource_manager::cpi::burn_resource(
            burn_cpi_ctx,
            resource_type as u8,
            *amount,
        )?;
    }

    //crafting item NFT
    let nft_cpi_accounts = MintItemNft {
        owner: ctx.accounts.owner.to_account_info(),
        item_metadata: ctx.accounts.item_metadata.to_account_info(),
        item_mint_authority: ctx.accounts.item_mint_authority.to_account_info(),
        item_mint: ctx.accounts.item_mint.to_account_info(),
        owner_item_ata: ctx.accounts.owner_item_ata.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
        associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
    };

    let nft_cpi_ctx = CpiContext::new(
        ctx.accounts.item_nft_program.to_account_info(),
        nft_cpi_accounts,
    );

    item_nft::cpi::mint_item_nft(nft_cpi_ctx, item_type, item_nonce)?;

    emit!(CraftItemRequested {
        item_type,
        recipe,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct CraftItem<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    pub resource_manager_program: Program<'info, ResourceManager>,
    pub item_nft_program: Program<'info, ItemNft>,

    #[account(
    seeds = [b"game_config"],
    bump = game_config.bump,
    seeds::program = resource_manager_program.key()
    )]
    pub game_config: Account<'info, GameConfig>,

    /// CHECK: checked in item_nft program
    #[account(mut)]
    pub item_metadata: UncheckedAccount<'info>,

    /// CHECK: checked in item_nft program
    pub item_mint_authority: UncheckedAccount<'info>,

    /// CHECK: checked in item_nft program
    #[account(mut)]
    pub item_mint: UncheckedAccount<'info>,

    /// CHECK: checked in item_nft program
    #[account(mut)]
    pub owner_item_ata: UncheckedAccount<'info>,

    /// CHECK: validated in resource_manager during CPI
    #[account(mut)]
    pub wood_mint: UncheckedAccount<'info>,
    /// CHECK: validated in resource_manager during CPI
    #[account(mut)]
    pub iron_mint: UncheckedAccount<'info>,
    /// CHECK: validated in resource_manager during CPI
    #[account(mut)]
    pub gold_mint: UncheckedAccount<'info>,
    /// CHECK: validated in resource_manager during CPI
    #[account(mut)]
    pub leather_mint: UncheckedAccount<'info>,
    /// CHECK: validated in resource_manager during CPI
    #[account(mut)]
    pub stone_mint: UncheckedAccount<'info>,
    /// CHECK: validated in resource_manager during CPI
    #[account(mut)]
    pub diamond_mint: UncheckedAccount<'info>,

    /// CHECK: validated in resource_manager during CPI
    #[account(mut)]
    pub owner_wood_ata: UncheckedAccount<'info>,
    /// CHECK: validated in resource_manager during CPI
    #[account(mut)]
    pub owner_iron_ata: UncheckedAccount<'info>,
    /// CHECK: validated in resource_manager during CPI
    #[account(mut)]
    pub owner_gold_ata: UncheckedAccount<'info>,
    /// CHECK: validated in resource_manager during CPI
    #[account(mut)]
    pub owner_leather_ata: UncheckedAccount<'info>,
    /// CHECK: validated in resource_manager during CPI
    #[account(mut)]
    pub owner_stone_ata: UncheckedAccount<'info>,
    /// CHECK: validated in resource_manager during CPI
    #[account(mut)]
    pub owner_diamond_ata: UncheckedAccount<'info>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[event]
pub struct CraftItemRequested {
    pub item_type: u8,
    pub recipe: [u64; 6],
}