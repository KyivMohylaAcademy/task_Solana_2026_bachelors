use anchor_lang::prelude::*;
use game_shared::{GAME_CONFIG_SEED, ResourceType};
use crate::state::GameConfig;

pub fn register_resource_mint(
    ctx: Context<RegisterResourceMint>,
    resource_type_raw: u8,
) -> Result<()> {
    crate::assert_admin(&ctx.accounts.game_config, &ctx.accounts.admin.key())?;
    let resource_type = ResourceType::try_from(resource_type_raw)?;
    ctx.accounts.game_config.resource_mints[resource_type as usize] = ctx.accounts.mint.key();
    msg!("Registered {} mint: {}", resource_type.symbol(), ctx.accounts.mint.key());

    Ok(())
}

pub fn register_magic_token_mint(ctx: Context<RegisterMagicMint>) -> Result<()> {
    crate::assert_admin(&ctx.accounts.game_config, &ctx.accounts.admin.key())?;
    ctx.accounts.game_config.magic_token_mint = ctx.accounts.mint.key();

    Ok(())
}

#[derive(Accounts)]
pub struct RegisterResourceMint<'info> {
    pub admin: Signer<'info>,

    #[account(mut, seeds = [GAME_CONFIG_SEED], bump = game_config.bump)]
    pub game_config: Account<'info, GameConfig>,

    /// CHECK: Any mint account; admin-only instruction — the address is stored and later verified per-operation.
    pub mint: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct RegisterMagicMint<'info> {
    pub admin: Signer<'info>,

    #[account(mut, seeds = [GAME_CONFIG_SEED], bump = game_config.bump)]
    pub game_config: Account<'info, GameConfig>,

    /// CHECK: Any mint account; admin-only instruction — the address is stored and later verified per-operation.
    pub mint: UncheckedAccount<'info>,
}
