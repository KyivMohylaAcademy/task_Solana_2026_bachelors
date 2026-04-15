use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{self, MintTo};

use crate::constants::{CONFIG_SEED, RESOURCE_AUTH_SEED};
use crate::helpers::{check_remaining_accounts, verify_minter};
use crate::state::GameConfig;

#[derive(Accounts)]
pub struct MintResources<'info> {
    #[account(
        seeds = [CONFIG_SEED],
        bump = game_config.bump
    )]
    pub game_config: Account<'info, GameConfig>,
    /// CHECK: owner is only used as a pubkey reference
    pub owner: UncheckedAccount<'info>,
    pub caller_authority: Signer<'info>,
    /// CHECK: PDA used only as a signing authority
    #[account(seeds = [RESOURCE_AUTH_SEED], bump)]
    pub resource_authority: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token2022>,
}

pub fn handler<'info>(
    ctx: Context<'_, '_, 'info, 'info, MintResources<'info>>,
    values: [u64; 6],
) -> Result<()> {
    verify_minter(ctx.accounts.caller_authority.key())?;

    let owner_key = ctx.accounts.owner.key();
    let cfg = &ctx.accounts.game_config;

    check_remaining_accounts(
        &ctx.remaining_accounts,
        cfg.resource_mints,
        owner_key,
    )?;

    let bump = ctx.bumps.resource_authority;
    let bump_arr = [bump];
    let seeds: &[&[u8]] = &[RESOURCE_AUTH_SEED, &bump_arr];
    let signer: &[&[&[u8]]] = &[seeds];

    for i in 0..6 {
        let amount = values[i];
        if amount == 0 {
            continue;
        }

        let mint_acc = ctx.remaining_accounts[i].clone();
        let ata_acc = ctx.remaining_accounts[i + 6].clone();

        let cpi_accounts = MintTo {
            mint: mint_acc,
            to: ata_acc,
            authority: ctx.accounts.resource_authority.to_account_info(),
        };

        token_interface::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                cpi_accounts,
                signer,
            ),
            amount,
        )?;
    }

    Ok(())
}