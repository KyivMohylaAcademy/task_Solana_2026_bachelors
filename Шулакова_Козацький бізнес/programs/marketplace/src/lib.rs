use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::Token;
use anchor_spl::token_2022::Token2022;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TransferChecked};

declare_id!("EYUdhNpcBMk3qkxtpExJyCt3CfBsUN19qxDNRAmCuM7m");

/// PDA seed used by marketplace CPI signer.
pub const MARKETPLACE_AUTHORITY_SEED: &[u8] = b"marketplace-authority";

#[program]
pub mod marketplace {
    use super::*;

    /// Sells an item into marketplace sink:
    /// NFT is burned and seller receives MagicToken reward.
    pub fn buy_item(ctx: Context<BuyItem>) -> Result<()> {
        require!(
            ctx.accounts.seller.key() != ctx.accounts.buyer.key(),
            MarketplaceError::BuyerMustDifferFromSeller
        );
        require_keys_eq!(
            ctx.accounts.item_metadata.owner,
            ctx.accounts.seller.key(),
            MarketplaceError::InvalidSeller
        );

        let item_type = ctx.accounts.item_metadata.item_type as usize;
        require!(item_type < 4, MarketplaceError::InvalidItemType);
        let sale_price = ctx.accounts.game_config.item_prices[item_type];
        require!(sale_price > 0, MarketplaceError::InvalidSalePrice);

        let bump = ctx.bumps.marketplace_authority;
        let signer_seeds: &[&[&[u8]]] = &[&[MARKETPLACE_AUTHORITY_SEED, &[bump]]];

        let burn_accounts = item_nft::cpi::accounts::BurnForMarketplace {
            item_metadata: ctx.accounts.item_metadata.to_account_info(),
            owner: ctx.accounts.seller.to_account_info(),
            authority: ctx.accounts.marketplace_authority.to_account_info(),
            nft_mint: ctx.accounts.nft_mint.to_account_info(),
            owner_nft_ata: ctx.accounts.seller_nft_ata.to_account_info(),
            mint_authority: ctx.accounts.item_mint_authority.to_account_info(),
            token_program: ctx.accounts.nft_token_program.to_account_info(),
        };
        let burn_ctx = CpiContext::new_with_signer(
            ctx.accounts.item_nft_program.to_account_info(),
            burn_accounts,
            signer_seeds,
        );
        item_nft::cpi::burn_for_marketplace(burn_ctx)?;

        let mint_accounts = magic_token::cpi::accounts::MintFromMarketplace {
            game_config: ctx.accounts.game_config.to_account_info(),
            magic_mint: ctx.accounts.magic_mint.to_account_info(),
            seller_magic_ata: ctx.accounts.seller_magic_ata.to_account_info(),
            owner: ctx.accounts.seller.to_account_info(),
            authority: ctx.accounts.marketplace_authority.to_account_info(),
            magic_mint_authority: ctx.accounts.magic_mint_authority.to_account_info(),
            token_program: ctx.accounts.token_program.to_account_info(),
        };
        let mint_ctx = CpiContext::new_with_signer(
            ctx.accounts.magic_token_program.to_account_info(),
            mint_accounts,
            signer_seeds,
        );
        magic_token::cpi::mint_from_marketplace(mint_ctx, sale_price)?;

        emit!(ItemSold {
            seller: ctx.accounts.seller.key(),
            buyer: ctx.accounts.buyer.key(),
            item_type: item_type as u8,
            sale_price,
        });

        Ok(())
    }

    /// Trades item between players for MagicToken.
    pub fn trade_item(ctx: Context<TradeItem>) -> Result<()> {
        require!(
            ctx.accounts.seller.key() != ctx.accounts.buyer.key(),
            MarketplaceError::BuyerMustDifferFromSeller
        );
        require_keys_eq!(
            ctx.accounts.item_metadata.owner,
            ctx.accounts.seller.key(),
            MarketplaceError::InvalidSeller
        );

        let item_type = ctx.accounts.item_metadata.item_type as usize;
        require!(item_type < 4, MarketplaceError::InvalidItemType);
        let sale_price = ctx.accounts.game_config.item_prices[item_type];
        require!(sale_price > 0, MarketplaceError::InvalidSalePrice);

        require_keys_eq!(
            ctx.accounts.magic_mint.key(),
            ctx.accounts.game_config.magic_token_mint,
            MarketplaceError::InvalidMagicMint
        );
        require_keys_eq!(
            ctx.accounts.seller_magic_ata.owner,
            ctx.accounts.seller.key(),
            MarketplaceError::InvalidSellerWallet
        );
        require_keys_eq!(
            ctx.accounts.buyer_magic_ata.owner,
            ctx.accounts.buyer.key(),
            MarketplaceError::InvalidBuyerWallet
        );
        require_keys_eq!(
            ctx.accounts.seller_magic_ata.mint,
            ctx.accounts.magic_mint.key(),
            MarketplaceError::InvalidSellerWallet
        );
        require_keys_eq!(
            ctx.accounts.buyer_magic_ata.mint,
            ctx.accounts.magic_mint.key(),
            MarketplaceError::InvalidBuyerWallet
        );

        let transfer_magic_accounts = TransferChecked {
            from: ctx.accounts.buyer_magic_ata.to_account_info(),
            mint: ctx.accounts.magic_mint.to_account_info(),
            to: ctx.accounts.seller_magic_ata.to_account_info(),
            authority: ctx.accounts.buyer.to_account_info(),
        };
        let transfer_magic_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            transfer_magic_accounts,
        );
        token_interface::transfer_checked(transfer_magic_ctx, sale_price, 0)?;

        let transfer_item_accounts = item_nft::cpi::accounts::TransferItem {
            item_metadata: ctx.accounts.item_metadata.to_account_info(),
            current_owner: ctx.accounts.seller.to_account_info(),
            new_owner: ctx.accounts.buyer.to_account_info(),
            nft_mint: ctx.accounts.nft_mint.to_account_info(),
            current_owner_nft_ata: ctx.accounts.seller_nft_ata.to_account_info(),
            new_owner_nft_ata: ctx.accounts.buyer_nft_ata.to_account_info(),
            mint_authority: ctx.accounts.item_mint_authority.to_account_info(),
            token_program: ctx.accounts.nft_token_program.to_account_info(),
            associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
            system_program: ctx.accounts.system_program.to_account_info(),
        };
        let transfer_item_ctx = CpiContext::new(
            ctx.accounts.item_nft_program.to_account_info(),
            transfer_item_accounts,
        );
        item_nft::cpi::transfer_item(transfer_item_ctx, ctx.accounts.buyer.key())?;

        emit!(ItemTraded {
            seller: ctx.accounts.seller.key(),
            buyer: ctx.accounts.buyer.key(),
            item_type: item_type as u8,
            sale_price,
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct BuyItem<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,
    pub buyer: Signer<'info>,
    pub game_config: Account<'info, resource_manager::GameConfig>,
    #[account(mut)]
    pub item_metadata: Account<'info, item_nft::ItemMetadata>,
    #[account(mut)]
    pub nft_mint: Account<'info, anchor_spl::token::Mint>,
    #[account(mut)]
    pub seller_nft_ata: Account<'info, anchor_spl::token::TokenAccount>,
    /// CHECK: PDA signer from this program.
    #[account(seeds = [MARKETPLACE_AUTHORITY_SEED], bump)]
    pub marketplace_authority: UncheckedAccount<'info>,
    /// CHECK: item_nft mint/freeze PDA.
    #[account(
        seeds = [item_nft::ITEM_MINT_AUTHORITY_SEED],
        bump,
        seeds::program = item_nft::ID
    )]
    pub item_mint_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub magic_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub seller_magic_ata: InterfaceAccount<'info, TokenAccount>,
    /// CHECK: magic_token mint authority PDA.
    #[account(
        seeds = [magic_token::MAGIC_MINT_AUTHORITY_SEED],
        bump,
        seeds::program = magic_token::ID
    )]
    pub magic_mint_authority: UncheckedAccount<'info>,
    pub item_nft_program: Program<'info, item_nft::program::ItemNft>,
    pub magic_token_program: Program<'info, magic_token::program::MagicToken>,
    pub token_program: Program<'info, Token2022>,
    pub nft_token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct TradeItem<'info> {
    #[account(mut)]
    pub seller: Signer<'info>,
    #[account(mut)]
    pub buyer: Signer<'info>,
    pub game_config: Account<'info, resource_manager::GameConfig>,
    #[account(mut)]
    pub item_metadata: Account<'info, item_nft::ItemMetadata>,
    pub nft_mint: Account<'info, anchor_spl::token::Mint>,
    #[account(mut)]
    pub seller_nft_ata: Account<'info, anchor_spl::token::TokenAccount>,
    #[account(mut)]
    pub buyer_nft_ata: Account<'info, anchor_spl::token::TokenAccount>,
    /// CHECK: item_nft mint/freeze PDA.
    #[account(
        seeds = [item_nft::ITEM_MINT_AUTHORITY_SEED],
        bump,
        seeds::program = item_nft::ID
    )]
    pub item_mint_authority: UncheckedAccount<'info>,
    pub magic_mint: InterfaceAccount<'info, Mint>,
    #[account(mut)]
    pub seller_magic_ata: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub buyer_magic_ata: InterfaceAccount<'info, TokenAccount>,
    pub item_nft_program: Program<'info, item_nft::program::ItemNft>,
    pub token_program: Program<'info, Token2022>,
    pub nft_token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[event]
pub struct ItemSold {
    pub seller: Pubkey,
    pub buyer: Pubkey,
    pub item_type: u8,
    pub sale_price: u64,
}

#[event]
pub struct ItemTraded {
    pub seller: Pubkey,
    pub buyer: Pubkey,
    pub item_type: u8,
    pub sale_price: u64,
}

#[error_code]
pub enum MarketplaceError {
    #[msg("Buyer must differ from seller")]
    BuyerMustDifferFromSeller,
    #[msg("Seller does not own this item")]
    InvalidSeller,
    #[msg("Item type must be in range 0..3")]
    InvalidItemType,
    #[msg("Item price is invalid")]
    InvalidSalePrice,
    #[msg("Seller wallet does not belong to seller")]
    InvalidSellerWallet,
    #[msg("Buyer wallet does not belong to buyer")]
    InvalidBuyerWallet,
    #[msg("Invalid MagicToken mint")]
    InvalidMagicMint,
}
