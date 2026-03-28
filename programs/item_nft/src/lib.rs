//! # Item NFT Program
//!
//! Provides helper instructions for querying and transferring game item NFTs.
//! Burning is handled exclusively by the marketplace program.

use anchor_lang::prelude::*;
use anchor_spl::{
    token_2022::Token2022,
    token_interface::{Mint, TokenAccount, transfer_checked, TransferChecked},
};

declare_id!("2ru3iCQDue1wkFsctpsvJ71ZxWtf76exdiyWMy7yoKWr");

pub const ITEM_METADATA_SEED: &[u8] = b"item_metadata";

#[error_code]
pub enum ItemNftError {
    #[msg("Only the NFT owner may transfer it")]
    NotOwner,
}

/// On-chain game metadata for an item NFT (mirrors crafting::ItemMetadata).
#[account]
#[derive(InitSpace)]
pub struct ItemMetadata {
    pub item_type: u8,
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}

#[program]
pub mod item_nft {
    use super::*;

    /// Transfer an item NFT from one player to another.
    ///
    /// Updates the `ItemMetadata` PDA to reflect the new owner.
    pub fn transfer_item(ctx: Context<TransferItem>) -> Result<()> {
        require!(
            ctx.accounts.item_metadata.owner == ctx.accounts.from_player.key(),
            ItemNftError::NotOwner
        );

        transfer_checked(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                TransferChecked {
                    from:      ctx.accounts.from_ata.to_account_info(),
                    mint:      ctx.accounts.nft_mint.to_account_info(),
                    to:        ctx.accounts.to_ata.to_account_info(),
                    authority: ctx.accounts.from_player.to_account_info(),
                },
            ),
            1,
            0,
        )?;

        ctx.accounts.item_metadata.owner = ctx.accounts.to_player.key();
        msg!(
            "NFT {} transferred from {} to {}",
            ctx.accounts.nft_mint.key(),
            ctx.accounts.from_player.key(),
            ctx.accounts.to_player.key()
        );
        Ok(())
    }
}

#[derive(Accounts)]
pub struct TransferItem<'info> {
    #[account(mut)]
    pub from_player: Signer<'info>,

    /// CHECK: destination wallet.
    pub to_player: AccountInfo<'info>,

    pub nft_mint: InterfaceAccount<'info, Mint>,

    #[account(mut, token::mint = nft_mint, token::authority = from_player)]
    pub from_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(mut, token::mint = nft_mint)]
    pub to_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        seeds  = [ITEM_METADATA_SEED, nft_mint.key().as_ref()],
        bump   = item_metadata.bump,
    )]
    pub item_metadata: Account<'info, ItemMetadata>,

    pub token_program: Program<'info, Token2022>,
}
