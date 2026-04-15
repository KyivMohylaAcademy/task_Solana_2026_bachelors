use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{self, Burn};

use crate::constants::{CONFIG_SEED, CRAFT_AUTH_SEED, CRAFT_PID};
use crate::errors::ResourceManagerError;
use crate::helpers::check_remaining_accounts;
use crate::state::GameConfig;

#[derive(Accounts)]
pub struct BurnResources<'info> {
    #[account(
        seeds = [CONFIG_SEED],
        bump = game_config.bump
    )]
    pub game_config: Account<'info, GameConfig>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub caller_authority: Signer<'info>,
    pub token_program: Program<'info, Token2022>,
}

pub fn handler<'info>(
    ctx: Context<'_, '_, 'info, 'info, BurnResources<'info>>,
    values: [u64; 6],
) -> Result<()> {
    let expected = Pubkey::find_program_address(
        &[CRAFT_AUTH_SEED],
        &CRAFT_PID,
    )
    .0;

    require_keys_eq!(
        ctx.accounts.caller_authority.key(),
        expected,
        ResourceManagerError::UnauthorizedBurner
    );

    let owner = ctx.accounts.owner.key();

    check_remaining_accounts(
        &ctx.remaining_accounts,
        ctx.accounts.game_config.resource_mints,
        owner,
    )?;

    for i in 0..6 {
        let amount = values[i];
        if amount == 0 {
            continue;
        }

        let mint_acc = ctx.remaining_accounts[i].clone();
        let ata_acc = ctx.remaining_accounts[i + 6].clone();

        let burn_ctx = Burn {
            mint: mint_acc,
            from: ata_acc,
            authority: ctx.accounts.owner.to_account_info(),
        };

        token_interface::burn(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                burn_ctx,
            ),
            amount,
        )?;
    }

    Ok(())
}