use anchor_lang::{accounts::interface_account::InterfaceAccount, prelude::*};
use anchor_spl::{
    associated_token::AssociatedToken,
    metadata::Metadata,
    token::Token,
    token_interface::{burn, Burn, Mint, TokenAccount, TokenInterface},
};
use game_shared::{ItemKind, RESOURCE_COUNT};
use item_nft::program::ItemNft;
use resource_manager::GameConfig;

declare_id!("G636oPG2NH7DEXMLnqrZPyMZ6exRee3pgnTA5qso1BiV");

#[program]
pub mod crafting {
    use super::*;

    /// Burns the required resources and mints the crafted NFT item.
    pub fn craft_item<'info>(
        ctx: Context<'_, '_, 'info, 'info, CraftItem<'info>>,
        item_type: u8,
    ) -> Result<()> {
        let item_kind = ItemKind::try_from(item_type)?;
        let recipe = item_kind.recipe();

        require!(
            ctx.remaining_accounts.len() >= RESOURCE_COUNT * 2,
            CraftingError::MissingCraftAccounts
        );

        for (index, amount) in recipe.iter().enumerate() {
            if *amount == 0 {
                continue;
            }

            let mint_info = &ctx.remaining_accounts[index];
            let token_account_info = &ctx.remaining_accounts[RESOURCE_COUNT + index];
            let mint_key = mint_info.key();
            let token_owner;
            let token_mint;
            let token_amount;

            {
                let mint_account = InterfaceAccount::<Mint>::try_from(mint_info)?;
                let token_account = InterfaceAccount::<TokenAccount>::try_from(token_account_info)?;

                require_keys_eq!(
                    mint_account.key(),
                    ctx.accounts.game_config.resource_mints[index],
                    CraftingError::InvalidResourceMint
                );
                require_keys_eq!(
                    token_account.mint,
                    mint_account.key(),
                    CraftingError::InvalidResourceTokenAccount
                );
                require_keys_eq!(
                    token_account.owner,
                    ctx.accounts.owner.key(),
                    CraftingError::InvalidResourceTokenAccount
                );
                require_gte!(
                    token_account.amount,
                    *amount,
                    CraftingError::InsufficientResources
                );

                token_owner = token_account.owner;
                token_mint = token_account.mint;
                token_amount = token_account.amount;
            }

            require_keys_eq!(
                token_mint,
                mint_key,
                CraftingError::InvalidResourceTokenAccount
            );
            require_keys_eq!(
                token_owner,
                ctx.accounts.owner.key(),
                CraftingError::InvalidResourceTokenAccount
            );
            require_gte!(token_amount, *amount, CraftingError::InsufficientResources);

            burn(
                CpiContext::new(
                    ctx.accounts.token_program.to_account_info(),
                    Burn {
                        from: token_account_info.clone(),
                        mint: mint_info.clone(),
                        authority: ctx.accounts.owner.to_account_info(),
                    },
                ),
                *amount,
            )?;
        }

        let cpi_accounts = item_nft::cpi::accounts::CreateItem {
            owner: ctx.accounts.owner.to_account_info(),
            item_metadata: ctx.accounts.item_metadata.to_account_info(),
            item_mint: ctx.accounts.item_mint.to_account_info(),
            owner_token_account: ctx.accounts.owner_item_token_account.to_account_info(),
            metadata: ctx.accounts.metadata.to_account_info(),
            master_edition: ctx.accounts.master_edition.to_account_info(),
            token_program: ctx.accounts.item_token_program.to_account_info(),
            associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
            token_metadata_program: ctx.accounts.token_metadata_program.to_account_info(),
            system_program: ctx.accounts.system_program.to_account_info(),
            rent: ctx.accounts.rent.to_account_info(),
        };

        item_nft::cpi::create_item(
            CpiContext::new(
                ctx.accounts.item_nft_program.to_account_info(),
                cpi_accounts,
            ),
            item_type,
        )
    }
}

/// Accounts required to burn recipe resources and mint one crafted NFT.
#[derive(Accounts)]
pub struct CraftItem<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    pub game_config: Account<'info, GameConfig>,
    pub item_nft_program: Program<'info, ItemNft>,
    /// CHECK: The CPI into `item_nft` initializes and validates this PDA.
    #[account(mut)]
    pub item_metadata: UncheckedAccount<'info>,
    #[account(mut)]
    pub item_mint: Signer<'info>,
    /// CHECK: The CPI into `item_nft` initializes the owner's ATA for the minted NFT.
    #[account(mut)]
    pub owner_item_token_account: UncheckedAccount<'info>,
    /// CHECK: Metaplex metadata PDA derived client-side and validated by the token metadata program.
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,
    /// CHECK: Metaplex master edition PDA derived client-side and validated by the token metadata program.
    #[account(mut)]
    pub master_edition: UncheckedAccount<'info>,
    pub token_program: Interface<'info, TokenInterface>,
    pub item_token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_metadata_program: Program<'info, Metadata>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

/// Errors returned by the crafting program.
#[error_code]
pub enum CraftingError {
    #[msg("Crafting requires six resource mints followed by six token accounts.")]
    MissingCraftAccounts,
    #[msg("The supplied resource mint does not match the game configuration.")]
    InvalidResourceMint,
    #[msg("The supplied resource token account does not match the owner or mint.")]
    InvalidResourceTokenAccount,
    #[msg("The player does not have enough resources for this recipe.")]
    InsufficientResources,
}
