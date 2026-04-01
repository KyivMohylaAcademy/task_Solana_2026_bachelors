use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};
use item_nft::{
    self,
    cpi::accounts::BurnItem,
    program::ItemNft,
    CALLER_AUTHORITY_SEED as ITEM_CALLER_AUTHORITY_SEED,
    ItemMetadata,
};
use magic_token::{
    self,
    cpi::accounts::MintMagic,
    program::MagicToken,
    CALLER_AUTHORITY_SEED as MAGIC_CALLER_AUTHORITY_SEED,
    MagicTokenConfig,
    MAGIC_CONFIG_SEED,
    MAGIC_MINT_AUTHORITY_SEED,
};
use resource_manager::{program::ResourceManager, GAME_CONFIG_SEED, GameConfig};

declare_id!("AV5mx5qccLS62SNkDGQF7XhuJ5GznzANexxa7arEovjU");

#[program]
pub mod marketplace {
    use super::*;

    /// Burns an item NFT and rewards the seller with MagicToken.
    pub fn sell_item(ctx: Context<SellItem>) -> Result<()> {
        let item_index = usize::from(ctx.accounts.item_metadata.item_type);
        require!(item_index < ctx.accounts.game_config.item_prices.len(), MarketplaceError::InvalidItemType);

        let price = ctx.accounts.game_config.item_prices[item_index];
        require_keys_eq!(
            ctx.accounts.game_config.magic_token_mint,
            ctx.accounts.magic_token_mint.key(),
            MarketplaceError::InvalidMagicMint
        );
        require_keys_eq!(
            ctx.accounts.magic_token_config.mint,
            ctx.accounts.magic_token_mint.key(),
            MarketplaceError::InvalidMagicMint
        );
        require_keys_eq!(
            ctx.accounts.seller_magic_token_account.owner,
            ctx.accounts.seller.key(),
            MarketplaceError::InvalidSeller
        );
        require_keys_eq!(
            ctx.accounts.seller_magic_token_account.mint,
            ctx.accounts.magic_token_mint.key(),
            MarketplaceError::InvalidMagicMint
        );

        let burn_accounts = BurnItem {
            owner: ctx.accounts.seller.to_account_info(),
            caller_program: ctx.accounts.marketplace_program.to_account_info(),
            caller_authority: ctx.accounts.caller_authority.to_account_info(),
            item_metadata: ctx.accounts.item_metadata.to_account_info(),
            item_mint: ctx.accounts.item_mint.to_account_info(),
            owner_item_token_account: ctx.accounts.seller_item_token_account.to_account_info(),
            token_program: ctx.accounts.token_program.to_account_info(),
        };
        let burn_signer: &[&[u8]] = &[ITEM_CALLER_AUTHORITY_SEED, &[ctx.bumps.caller_authority]];
        let burn_binding = [burn_signer];
        let burn_context = CpiContext::new_with_signer(
            ctx.accounts.item_nft_program.to_account_info(),
            burn_accounts,
            &burn_binding,
        );
        item_nft::cpi::burn_item(burn_context)?;

        let mint_accounts = MintMagic {
            magic_token_config: ctx.accounts.magic_token_config.to_account_info(),
            caller_program: ctx.accounts.marketplace_program.to_account_info(),
            caller_authority: ctx.accounts.caller_authority.to_account_info(),
            magic_mint_authority: ctx.accounts.magic_mint_authority.to_account_info(),
            magic_token_mint: ctx.accounts.magic_token_mint.to_account_info(),
            destination_token_account: ctx.accounts.seller_magic_token_account.to_account_info(),
            token_program: ctx.accounts.token_program.to_account_info(),
        };
        let mint_signer: &[&[u8]] = &[MAGIC_CALLER_AUTHORITY_SEED, &[ctx.bumps.caller_authority]];
        let mint_binding = [mint_signer];
        let mint_context = CpiContext::new_with_signer(
            ctx.accounts.magic_token_program.to_account_info(),
            mint_accounts,
            &mint_binding,
        );
        magic_token::cpi::mint_magic(mint_context, price)
    }
}

#[derive(Accounts)]
pub struct SellItem<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,
    #[account(
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump,
        seeds::program = resource_manager_program.key()
    )]
    pub game_config: Account<'info, GameConfig>,
    #[account(
        seeds = [MAGIC_CONFIG_SEED],
        bump = magic_token_config.bump,
        seeds::program = magic_token_program.key()
    )]
    pub magic_token_config: Account<'info, MagicTokenConfig>,
    #[account(executable, address = crate::ID)]
    /// CHECK: Current program account used by CPI authorization.
    pub marketplace_program: UncheckedAccount<'info>,
    #[account(
        seeds = [ITEM_CALLER_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: PDA signer derived from this program id.
    pub caller_authority: UncheckedAccount<'info>,
    #[account(
        seeds = [MAGIC_MINT_AUTHORITY_SEED],
        bump,
        seeds::program = magic_token_program.key()
    )]
    /// CHECK: External PDA used as the MagicToken mint authority.
    pub magic_mint_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub item_metadata: Account<'info, ItemMetadata>,
    #[account(mut)]
    pub item_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub seller_item_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub magic_token_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub seller_magic_token_account: InterfaceAccount<'info, TokenAccount>,
    pub resource_manager_program: Program<'info, ResourceManager>,
    pub item_nft_program: Program<'info, ItemNft>,
    pub magic_token_program: Program<'info, MagicToken>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[error_code]
pub enum MarketplaceError {
    #[msg("Invalid item type.")]
    InvalidItemType,
    #[msg("Invalid seller account.")]
    InvalidSeller,
    #[msg("Invalid MagicToken mint.")]
    InvalidMagicMint,
}
