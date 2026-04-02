use anchor_lang::prelude::*;
use anchor_spl::token_interface::{burn, Burn, Mint, TokenAccount, TokenInterface};
use item_nft::state::ItemMetadata;
use magic_token::cpi::accounts::MintMagicReward;
use magic_token::program::MagicToken;
use magic_token::state::MagicTokenConfig;
use crate::constants::prices::get_item_price;
use crate::constants::seeds::MARKETPLACE_AUTHORITY_SEED;
use crate::errors::MarketplaceError;
use crate::state::ItemSaleRequested;

pub fn sell_item_handler(ctx: Context<SellItem>, item_type: u8) -> Result<()> {
    let reward_amount = get_item_price(item_type).ok_or(MarketplaceError::InvalidItemType)?;

    require!(
        ctx.accounts.item_metadata.item_type == item_type,
        MarketplaceError::ItemTypeMismatch
    );

    require_keys_eq!(
        ctx.accounts.item_metadata.owner,
        ctx.accounts.owner.key(),
        MarketplaceError::InvalidItemOwner
    );

    require_keys_eq!(
        ctx.accounts.item_metadata.mint,
        ctx.accounts.item_mint.key(),
        MarketplaceError::ItemMintMismatch
    );

    require_keys_eq!(
        ctx.accounts.owner_item_ata.owner,
        ctx.accounts.owner.key(),
        MarketplaceError::InvalidItemTokenAccount
    );

    require_keys_eq!(
        ctx.accounts.owner_item_ata.mint,
        ctx.accounts.item_mint.key(),
        MarketplaceError::InvalidItemTokenAccount
    );

    require!(
        ctx.accounts.owner_item_ata.amount >= 1,
        MarketplaceError::ItemTokenMissing
    );

    //burn the NFT from seller ATA
    let burn_accounts = Burn {
        mint: ctx.accounts.item_mint.to_account_info(),
        from: ctx.accounts.owner_item_ata.to_account_info(),
        authority: ctx.accounts.owner.to_account_info(),
    };

    let burn_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        burn_accounts,
    );

    burn(burn_ctx, 1)?;

    let cpi_accounts = MintMagicReward {
        magic_token_config: ctx.accounts.magic_token_config.to_account_info(),
        marketplace_authority: ctx.accounts.marketplace_authority.to_account_info(),
        marketplace_program: ctx.accounts.marketplace_program.to_account_info(),
        magic_token_authority: ctx.accounts.magic_token_authority.to_account_info(),
        magic_token_mint: ctx.accounts.magic_token_mint.to_account_info(),
        owner_magic_token_ata: ctx.accounts.owner_magic_token_ata.to_account_info(),
        token_program: ctx.accounts.token_program.to_account_info(),
    };

    let authority_bump = ctx.bumps.marketplace_authority;
    let signer_seeds: &[&[u8]] = &[
        MARKETPLACE_AUTHORITY_SEED,
        &[authority_bump],
    ];
    let signer = &[signer_seeds];

    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.magic_token_program.to_account_info(),
        cpi_accounts,
        signer,
    );

    magic_token::cpi::mint_magic_reward(cpi_ctx, reward_amount)?;

    emit!(ItemSaleRequested {
        owner: ctx.accounts.owner.key(),
        item_type,
        item_mint: ctx.accounts.item_mint.key(),
        reward_amount,
    });

    Ok(())
}

#[derive(Accounts)]
pub struct SellItem<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    /// CHECK: marketplace PDA signer, validated by seeds constraint
    #[account(
        seeds = [MARKETPLACE_AUTHORITY_SEED],
        bump
    )]
    pub marketplace_authority: UncheckedAccount<'info>,
    /// CHECK: validated by fixed address constraint against this program ID
    #[account(address = crate::ID)]
    pub marketplace_program: UncheckedAccount<'info>,
    pub magic_token_program: Program<'info, MagicToken>,

    #[account(
    seeds = [b"magic_token_config"],
    bump = magic_token_config.bump,
    seeds::program = magic_token_program.key()
    )]
    pub magic_token_config: Account<'info, MagicTokenConfig>,

    /// CHECK: checked in magic_token program
    pub magic_token_authority: UncheckedAccount<'info>,

    /// CHECK: checked in magic_token program
    #[account(mut)]
    pub magic_token_mint: UncheckedAccount<'info>,

    /// CHECK: checked in magic_token program
    #[account(mut)]
    pub owner_magic_token_ata: UncheckedAccount<'info>,
    pub token_program: Interface<'info, TokenInterface>,
    pub item_metadata: Account<'info, ItemMetadata>,

    #[account(mut)]
    pub item_mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub owner_item_ata: InterfaceAccount<'info, TokenAccount>,
}