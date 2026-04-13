use anchor_lang::prelude::*;
use anchor_spl::token_2022::{burn, Burn, Token2022};
use anchor_spl::token_interface::{Mint, TokenAccount};
use game_shared::{GAME_CONFIG_SEED, require_cpi_authority};
use crate::state::GameConfig;

pub fn handler(
    ctx: Context<BurnResource>,
    amount: u64
) -> Result<()> {
    let cfg = &ctx.accounts.game_config;
    require_cpi_authority(
        &ctx.accounts.caller_authority.key(),
        &[&cfg.crafting_program],
    )?;

    burn(
        CpiContext::new(
            ctx.accounts.token_program.key(),
            Burn {
                mint:      ctx.accounts.mint.to_account_info(),
                from:      ctx.accounts.from_ata.to_account_info(),
                authority: ctx.accounts.player.to_account_info(),
            },
        ),
        amount
    )?;

    Ok(())
}

#[derive(Accounts)]
#[instruction(resource_type: u8)]
pub struct BurnResource<'info> {
    pub caller_authority: Signer<'info>,

    pub player: Signer<'info>,

    #[account(seeds = [GAME_CONFIG_SEED], bump = game_config.bump)]
    pub game_config: Account<'info, GameConfig>,

    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub from_ata: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Program<'info, Token2022>,
}
