use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::Token,
    token_2022::Token2022,
};
use game_shared::{
    recipe, CPI_AUTHORITY_SEED, GAME_CONFIG_SEED, GameError, ItemType,
};
use item_nft::cpi::accounts::MintItemNft;
use item_nft::cpi::mint_item_nft;
use resource_manager::cpi::accounts::BurnResource;
use resource_manager::cpi::burn_resource;
use resource_manager::GameConfig;

/// Extracts and names the six NFT accounts from the tail of `remaining_accounts`.
struct NftAccounts<'info> {
    mint_authority: AccountInfo<'info>,
    nft_mint:       AccountInfo<'info>,
    recipient_ata:  AccountInfo<'info>,
    item_metadata:  AccountInfo<'info>,
    nft_metadata:   AccountInfo<'info>,
    master_edition: AccountInfo<'info>,
}

impl<'info> NftAccounts<'info> {
    const COUNT: usize = 6;

    fn from_slice(rem: &[AccountInfo<'info>], start: usize) -> Result<Self> {
        require!(rem.len() >= start + Self::COUNT, GameError::InsufficientResources);
        Ok(Self {
            mint_authority: rem[start].to_account_info(),
            nft_mint:       rem[start + 1].to_account_info(),
            recipient_ata:  rem[start + 2].to_account_info(),
            item_metadata:  rem[start + 3].to_account_info(),
            nft_metadata:   rem[start + 4].to_account_info(),
            master_edition: rem[start + 5].to_account_info(),
        })
    }
}

pub fn handler<'info>(
    ctx: Context<'info, CraftItem<'info>>,
    item_type_raw: u8,
    nft_uri: String,
) -> Result<()> {
    let item_type = ItemType::try_from(item_type_raw)?;
    let ingredients = recipe(item_type);
    let cfg = &ctx.accounts.game_config;

    let cpi_bump = ctx.bumps.cpi_authority;
    let cpi_seeds: &[&[u8]] = &[CPI_AUTHORITY_SEED, &[cpi_bump]];

    let rem  = ctx.remaining_accounts;
    let ing_count = ingredients.len();
    require!(rem.len() >= ing_count * 2 + NftAccounts::COUNT, GameError::InsufficientResources);

    for (i, &(resource_type, amount)) in ingredients.iter().enumerate() {
        let mint_info = rem[i * 2].to_account_info();
        let ata_info  = rem[i * 2 + 1].to_account_info();

        require!(
            mint_info.key() == cfg.resource_mints[resource_type as usize],
            GameError::InsufficientResources
        );

        burn_resource(
            CpiContext::new_with_signer(
                ctx.accounts.resource_manager_program.key(),
                BurnResource {
                    caller_authority: ctx.accounts.cpi_authority.to_account_info(),
                    player:           ctx.accounts.player.to_account_info(),
                    game_config:      ctx.accounts.game_config.to_account_info(),
                    mint:             mint_info,
                    from_ata:         ata_info,
                    token_program:    ctx.accounts.token_program_2022.to_account_info(),
                },
                &[cpi_seeds],
            ),
            resource_type as u8,
            amount,
        )?;

        msg!("Burned {}× {}", amount, resource_type.name());
    }

    let nft = NftAccounts::from_slice(rem, ing_count * 2)?;
    mint_item_nft(
        CpiContext::new_with_signer(
            ctx.accounts.item_nft_program.key(),
            MintItemNft {
                caller_authority:         ctx.accounts.cpi_authority.to_account_info(),
                payer:                    ctx.accounts.player.to_account_info(),
                recipient:                ctx.accounts.player.to_account_info(),
                game_config:              ctx.accounts.game_config.to_account_info(),
                mint_authority:           nft.mint_authority,
                mint:                     nft.nft_mint,
                recipient_ata:            nft.recipient_ata,
                item_metadata:            nft.item_metadata,
                nft_metadata:             nft.nft_metadata,
                master_edition:           nft.master_edition,
                metadata_program:         ctx.accounts.metadata_program.to_account_info(),
                token_program:            ctx.accounts.token_program.to_account_info(),
                associated_token_program: ctx.accounts.associated_token_program.to_account_info(),
                system_program:           ctx.accounts.system_program.to_account_info(),
                rent:                     ctx.accounts.rent.to_account_info(),
            },
            &[cpi_seeds],
        ),
        item_type as u8,
        nft_uri,
    )?;

    msg!("Crafted: {}", item_type.name());
    Ok(())
}

#[derive(Accounts)]
pub struct CraftItem<'info> {
    #[account(mut)]
    pub player: Signer<'info>,

    #[account(
        seeds          = [GAME_CONFIG_SEED],
        bump           = game_config.bump,
        seeds::program = resource_manager::ID,
    )]
    pub game_config: Account<'info, GameConfig>,

    #[account(seeds = [CPI_AUTHORITY_SEED], bump)]
    pub cpi_authority: SystemAccount<'info>,

    pub resource_manager_program: Program<'info, resource_manager::program::ResourceManager>,

    pub item_nft_program: Program<'info, item_nft::program::ItemNft>,

    /// CHECK: Metaplex Token Metadata program; passed through to item_nft CPI which validates it.
    pub metadata_program: UncheckedAccount<'info>,

    pub token_program_2022:       Program<'info, Token2022>,
    pub token_program:            Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program:           Program<'info, System>,
    pub rent:                     Sysvar<'info, Rent>,
}
