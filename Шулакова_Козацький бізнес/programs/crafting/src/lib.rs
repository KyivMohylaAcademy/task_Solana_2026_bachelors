use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;

declare_id!("dtxvpAKVWntxiLckJyX2CBuB7B3cFxqwSQsGQkd97kG");

/// PDA seed used by crafting CPI signer.
pub const CRAFTING_AUTHORITY_SEED: &[u8] = b"crafting-authority";

#[program]
pub mod crafting {
    use super::*;

    /// Crafts an item by burning required resources and minting NFT metadata.
    pub fn craft_item<'info>(
        ctx: Context<'_, '_, '_, 'info, CraftItem<'info>>,
        item_type: u8,
        uri: String,
    ) -> Result<()> {
        require!(item_type < 4, CraftingError::InvalidItemType);
        require!(!uri.trim().is_empty(), CraftingError::InvalidUri);

        let recipe = recipe_for(item_type)?;
        let bump = ctx.bumps.crafting_authority;
        let signer_seeds: &[&[&[u8]]] = &[&[CRAFTING_AUTHORITY_SEED, &[bump]]];

        let burn_accounts = resource_manager::cpi::accounts::BurnResources {
            game_config: ctx.accounts.game_config.to_account_info(),
            owner: ctx.accounts.owner.to_account_info(),
            caller_authority: ctx.accounts.crafting_authority.to_account_info(),
            token_program: ctx.accounts.token_program.to_account_info(),
        };
        let burn_ctx = CpiContext::new_with_signer(
            ctx.accounts.resource_manager_program.to_account_info(),
            burn_accounts,
            signer_seeds,
        )
        .with_remaining_accounts(ctx.remaining_accounts.to_vec());
        resource_manager::cpi::burn_resources(burn_ctx, recipe)?;

        let (name, symbol) = item_label(item_type)?;

        let mint_item_accounts = item_nft::cpi::accounts::MintItemViaCrafting {
            item_metadata: ctx.accounts.item_metadata.to_account_info(),
            nft_mint: ctx.accounts.nft_mint.to_account_info(),
            owner_nft_ata: ctx.accounts.owner_nft_ata.to_account_info(),
            metadata_account: ctx.accounts.metadata_account.to_account_info(),
            master_edition_account: ctx.accounts.master_edition_account.to_account_info(),
            owner: ctx.accounts.owner.to_account_info(),
            payer: ctx.accounts.owner.to_account_info(),
            authority: ctx.accounts.crafting_authority.to_account_info(),
            mint_authority: ctx.accounts.item_mint_authority.to_account_info(),
            token_metadata_program: ctx.accounts.token_metadata_program.to_account_info(),
            token_program: ctx.accounts.nft_token_program.to_account_info(),
            associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
            system_program: ctx.accounts.system_program.to_account_info(),
            rent: ctx.accounts.rent.to_account_info(),
        };
        let mint_item_ctx = CpiContext::new_with_signer(
            ctx.accounts.item_nft_program.to_account_info(),
            mint_item_accounts,
            signer_seeds,
        );
        item_nft::cpi::mint_item_via_crafting(
            mint_item_ctx,
            ctx.accounts.owner.key(),
            item_type,
            name,
            symbol,
            uri,
        )?;

        emit!(ItemCrafted {
            owner: ctx.accounts.owner.key(),
            mint: ctx.accounts.nft_mint.key(),
            item_type,
            consumed_recipe: recipe,
        });

        Ok(())
    }
}

/// Returns required resource amounts for each item type.
fn recipe_for(item_type: u8) -> Result<[u64; 6]> {
    let recipe = match item_type {
        // 0: Cossack Sabre -> 1 wood, 3 iron, 1 leather
        0 => [1, 3, 0, 1, 0, 0],
        // 1: Elder Staff -> 2 wood, 1 gold, 1 diamond
        1 => [2, 0, 1, 0, 0, 1],
        // 2: Character Armor
        2 => [0, 2, 1, 4, 0, 0],
        // 3: Battle Bracelet
        3 => [0, 4, 2, 0, 0, 2],
        _ => return err!(CraftingError::InvalidItemType),
    };

    Ok(recipe)
}

/// Returns predefined display labels for item types.
fn item_label(item_type: u8) -> Result<(String, String)> {
    let item = match item_type {
        0 => ("Shablya Kozaka", "SABRE"),
        1 => ("Posokh Starishyny", "STAFF"),
        2 => ("Bronya Kharakternyka", "ARMOR"),
        3 => ("Boyovyi Braslet", "BRACE"),
        _ => return err!(CraftingError::InvalidItemType),
    };
    Ok((item.0.to_string(), item.1.to_string()))
}

#[derive(Accounts)]
pub struct CraftItem<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    pub game_config: Account<'info, resource_manager::GameConfig>,
    /// CHECK: PDA signer used in CPI calls to resource_manager and item_nft.
    #[account(seeds = [CRAFTING_AUTHORITY_SEED], bump)]
    pub crafting_authority: UncheckedAccount<'info>,
    /// CHECK: PDA signer from item_nft used as mint/freeze authority.
    #[account(
        seeds = [item_nft::ITEM_MINT_AUTHORITY_SEED],
        bump,
        seeds::program = item_nft::ID
    )]
    pub item_mint_authority: UncheckedAccount<'info>,
    /// CHECK: account is initialized in item_nft program through CPI.
    #[account(mut)]
    pub item_metadata: UncheckedAccount<'info>,
    /// Mint keypair signer; initialized in item_nft program through CPI.
    #[account(mut)]
    pub nft_mint: Signer<'info>,
    /// CHECK: ATA is initialized in item_nft program through CPI.
    #[account(mut)]
    pub owner_nft_ata: UncheckedAccount<'info>,
    /// CHECK: metadata PDA for Metaplex account.
    #[account(mut)]
    pub metadata_account: UncheckedAccount<'info>,
    /// CHECK: master edition PDA for Metaplex account.
    #[account(mut)]
    pub master_edition_account: UncheckedAccount<'info>,
    /// CHECK: checked in item_nft by explicit program id.
    pub token_metadata_program: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token2022>,
    /// CHECK: checked in item_nft by explicit program id.
    pub nft_token_program: UncheckedAccount<'info>,
    /// CHECK: checked in item_nft by explicit program id.
    pub associated_token_program: UncheckedAccount<'info>,
    pub resource_manager_program: Program<'info, resource_manager::program::ResourceManager>,
    pub item_nft_program: Program<'info, item_nft::program::ItemNft>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[event]
pub struct ItemCrafted {
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub item_type: u8,
    pub consumed_recipe: [u64; 6],
}

#[error_code]
pub enum CraftingError {
    #[msg("Item type must be in range 0..3")]
    InvalidItemType,
    #[msg("Item URI cannot be empty")]
    InvalidUri,
}
