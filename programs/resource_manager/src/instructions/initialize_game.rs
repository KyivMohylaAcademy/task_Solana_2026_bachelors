use anchor_lang::{
    prelude::*,
    system_program::{self, CreateAccount},
};
use anchor_spl::{
    token_2022_extensions::{
        metadata_pointer::{metadata_pointer_initialize, MetadataPointerInitialize},
        token_metadata::{token_metadata_initialize, TokenMetadataInitialize},
    },
    token_interface::{
        initialize_mint2,
        spl_token_2022::{self, extension::ExtensionType},
        InitializeMint2,
        TokenInterface,
    },
};
use game_common::{
    derive_magic_token_mint, derive_resource_mint, resource_profile, ResourceType,
    GAME_CONFIG_SEED, ITEM_COUNT, RESOURCE_AUTHORITY_SEED, RESOURCE_MINT_SEED,
};
use spl_token_metadata_interface::state::TokenMetadata;

use crate::{errors::ResourceManagerError, state::GameConfig};

/// Accounts required to initialize all resource mints and the global game config PDA.
#[derive(Accounts)]
pub struct InitializeGame<'info> {
    /// Admin funding all PDA allocations for the initial game setup.
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
        init,
        payer = admin,
        seeds = [GAME_CONFIG_SEED],
        bump,
        space = 8 + GameConfig::INIT_SPACE
    )]
    /// Global game configuration PDA storing resource mints, reward mint, and item prices.
    pub game_config: Box<Account<'info, GameConfig>>,
    #[account(
        seeds = [RESOURCE_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: This PDA is the canonical mint authority for every resource mint.
    pub resource_authority: UncheckedAccount<'info>,
    /// CHECK: Address is verified against the canonical wood mint PDA and the account is initialized manually.
    #[account(mut)]
    pub wood_mint: UncheckedAccount<'info>,
    /// CHECK: Address is verified against the canonical iron mint PDA and the account is initialized manually.
    #[account(mut)]
    pub iron_mint: UncheckedAccount<'info>,
    /// CHECK: Address is verified against the canonical gold mint PDA and the account is initialized manually.
    #[account(mut)]
    pub gold_mint: UncheckedAccount<'info>,
    /// CHECK: Address is verified against the canonical leather mint PDA and the account is initialized manually.
    #[account(mut)]
    pub leather_mint: UncheckedAccount<'info>,
    /// CHECK: Address is verified against the canonical stone mint PDA and the account is initialized manually.
    #[account(mut)]
    pub stone_mint: UncheckedAccount<'info>,
    /// CHECK: Address is verified against the canonical diamond mint PDA and the account is initialized manually.
    #[account(mut)]
    pub diamond_mint: UncheckedAccount<'info>,
    /// CHECK: This address must match the reward mint PDA derived by the magic_token program.
    pub magic_token_mint: UncheckedAccount<'info>,
    #[account(address = anchor_spl::token_interface::spl_token_2022::ID)]
    /// Token-2022 program used to initialize and manage all resource mints.
    pub token_program: Interface<'info, TokenInterface>,
    /// System program used to allocate mint PDA accounts.
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeGame>, item_prices: [u64; ITEM_COUNT]) -> Result<()> {
    require!(
        item_prices.iter().all(|price| *price > 0),
        ResourceManagerError::InvalidItemPrice
    );

    let expected_magic_token_mint = derive_magic_token_mint().0;
    require_keys_eq!(
        ctx.accounts.magic_token_mint.key(),
        expected_magic_token_mint,
        ResourceManagerError::InvalidMagicTokenMint
    );

    for (resource_index, mint_account) in [
        (0u8, &ctx.accounts.wood_mint),
        (1u8, &ctx.accounts.iron_mint),
        (2u8, &ctx.accounts.gold_mint),
        (3u8, &ctx.accounts.leather_mint),
        (4u8, &ctx.accounts.stone_mint),
        (5u8, &ctx.accounts.diamond_mint),
    ] {
        initialize_resource_mint(
            &ctx.accounts.admin,
            mint_account,
            &ctx.accounts.resource_authority,
            &ctx.accounts.token_program,
            &ctx.accounts.system_program,
            ResourceType::try_from(resource_index)
                .map_err(|_| error!(ResourceManagerError::InvalidResourceType))?,
            ctx.bumps.resource_authority,
        )?;
    }

    let config = &mut ctx.accounts.game_config;
    config.admin = ctx.accounts.admin.key();
    config.resource_mints = [
        ctx.accounts.wood_mint.key(),
        ctx.accounts.iron_mint.key(),
        ctx.accounts.gold_mint.key(),
        ctx.accounts.leather_mint.key(),
        ctx.accounts.stone_mint.key(),
        ctx.accounts.diamond_mint.key(),
    ];
    config.magic_token_mint = ctx.accounts.magic_token_mint.key();
    config.item_prices = item_prices;
    config.bump = ctx.bumps.game_config;

    Ok(())
}

fn initialize_resource_mint<'info>(
    admin: &Signer<'info>,
    mint_account: &UncheckedAccount<'info>,
    resource_authority: &UncheckedAccount<'info>,
    token_program: &Interface<'info, TokenInterface>,
    system_program: &Program<'info, System>,
    resource_type: ResourceType,
    resource_authority_bump: u8,
) -> Result<()> {
    let resource_index = resource_type as u8;
    let (expected_mint, mint_bump) = derive_resource_mint(resource_index);
    require_keys_eq!(
        mint_account.key(),
        expected_mint,
        ResourceManagerError::InvalidResourceMint
    );

    let (name, symbol, uri) = resource_profile(resource_type);
    let token_metadata = TokenMetadata {
        update_authority: Some(resource_authority.key()).try_into()?,
        mint: mint_account.key(),
        name: name.to_string(),
        symbol: symbol.to_string(),
        uri: uri.to_string(),
        additional_metadata: vec![],
    };
    let mint_len =
        ExtensionType::try_calculate_account_len::<spl_token_2022::state::Mint>(&[
            ExtensionType::MetadataPointer,
        ])?;
    let final_mint_len = mint_len + token_metadata.tlv_size_of()?;
    let rent = Rent::get()?;
    let signer_seeds: &[&[u8]] =
        &[RESOURCE_MINT_SEED, &[resource_index], &[mint_bump]];
    let signer = [signer_seeds];

    let create_accounts = CreateAccount {
        from: admin.to_account_info(),
        to: mint_account.to_account_info(),
    };
    let create_ctx = CpiContext::new_with_signer(
        system_program.to_account_info(),
        create_accounts,
        &signer,
    );
    system_program::create_account(
        create_ctx,
        rent.minimum_balance(final_mint_len),
        mint_len as u64,
        &anchor_spl::token_interface::spl_token_2022::ID,
    )?;

    let pointer_accounts = MetadataPointerInitialize {
        token_program_id: token_program.to_account_info(),
        mint: mint_account.to_account_info(),
    };
    let pointer_ctx = CpiContext::new(token_program.to_account_info(), pointer_accounts);
    metadata_pointer_initialize(
        pointer_ctx,
        Some(resource_authority.key()),
        Some(mint_account.key()),
    )?;

    let initialize_accounts = InitializeMint2 {
        mint: mint_account.to_account_info(),
    };
    let initialize_ctx =
        CpiContext::new(token_program.to_account_info(), initialize_accounts);
    initialize_mint2(
        initialize_ctx,
        0,
        &resource_authority.key(),
        Some(&resource_authority.key()),
    )?;

    let authority_signer_seeds: &[&[u8]] =
        &[RESOURCE_AUTHORITY_SEED, &[resource_authority_bump]];
    let authority_signer = [authority_signer_seeds];
    let metadata_accounts = TokenMetadataInitialize {
        token_program_id: token_program.to_account_info(),
        metadata: mint_account.to_account_info(),
        update_authority: resource_authority.to_account_info(),
        mint_authority: resource_authority.to_account_info(),
        mint: mint_account.to_account_info(),
    };
    let metadata_ctx = CpiContext::new_with_signer(
        token_program.to_account_info(),
        metadata_accounts,
        &authority_signer,
    );
    token_metadata_initialize(
        metadata_ctx,
        token_metadata.name,
        token_metadata.symbol,
        token_metadata.uri,
    )
}
