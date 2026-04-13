use anchor_lang::prelude::*;
use anchor_spl::token::Mint;
use game_shared::{GAME_CONFIG_SEED, ITEM_METADATA_SEED, require_cpi_authority};
use resource_manager::GameConfig;
use crate::state::ItemMetadata;

pub fn handler(ctx: Context<UpdateItemOwner>, new_owner: Pubkey) -> Result<()> {
    let cfg = &ctx.accounts.game_config;
    require_cpi_authority(
        &ctx.accounts.caller_authority.key(),
        &[&cfg.marketplace_program],
    )?;

    ctx.accounts.item_metadata.owner = new_owner;
    msg!("ItemMetadata owner updated to: {}", new_owner);

    Ok(())
}

#[derive(Accounts)]
pub struct UpdateItemOwner<'info> {
    pub caller_authority: Signer<'info>,

    #[account(
        seeds          = [GAME_CONFIG_SEED],
        bump           = game_config.bump,
        seeds::program = resource_manager::ID,
    )]
    pub game_config: Account<'info, GameConfig>,

    pub mint: Account<'info, Mint>,

    #[account(
        mut,
        seeds = [ITEM_METADATA_SEED, mint.key().as_ref()],
        bump  = item_metadata.bump,
    )]
    pub item_metadata: Account<'info, ItemMetadata>,
}
