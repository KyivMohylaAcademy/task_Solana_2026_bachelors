use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};
use crate::constants::seeds::*;
use crate::state::GameConfig;
pub fn handler(
    ctx: Context<InitializeGame>,
    item_prices: [u64; 4],
) -> Result<()> {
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
    game_config.magic_token_mint = Pubkey::default();
    game_config.item_prices = item_prices;
    game_config.bump = ctx.bumps.game_config;

    Ok(())
}

#[derive(Accounts)]
pub struct InitializeGame<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + GameConfig::INIT_SPACE,
        seeds = [GAME_CONFIG_SEED],
        bump
    )]
    pub game_config: Account<'info, GameConfig>,

    #[account(mut)]
    pub admin: Signer<'info>,

    /// CHECK: PDA used only as mint authority for the resource mints.
    #[account(
        seeds = [RESOURCE_AUTHORITY_SEED],
        bump
    )]
    pub resource_authority: UncheckedAccount<'info>,

    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = resource_authority,
        mint::freeze_authority = resource_authority,
        mint::token_program = token_program,
        seeds = [MINT_SEED, WOOD_SEED],
        bump
    )]
    pub wood_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = resource_authority,
        mint::freeze_authority = resource_authority,
        mint::token_program = token_program,
        seeds = [MINT_SEED, IRON_SEED],
        bump
    )]
    pub iron_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = resource_authority,
        mint::freeze_authority = resource_authority,
        mint::token_program = token_program,
        seeds = [MINT_SEED, GOLD_SEED],
        bump
    )]
    pub gold_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = resource_authority,
        mint::freeze_authority = resource_authority,
        mint::token_program = token_program,
        seeds = [MINT_SEED, LEATHER_SEED],
        bump
    )]
    pub leather_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = resource_authority,
        mint::freeze_authority = resource_authority,
        mint::token_program = token_program,
        seeds = [MINT_SEED, STONE_SEED],
        bump
    )]
    pub stone_mint: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer = admin,
        mint::decimals = 0,
        mint::authority = resource_authority,
        mint::freeze_authority = resource_authority,
        mint::token_program = token_program,
        seeds = [MINT_SEED, DIAMOND_SEED],
        bump
    )]
    pub diamond_mint: InterfaceAccount<'info, Mint>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}