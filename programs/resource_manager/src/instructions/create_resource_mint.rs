//! Instruction: Register a new Token-2022 resource mint with on-chain metadata.
//!
//! The mint account must be pre-created client-side with the `MetadataPointer` extension
//! pointing to itself, and with `ResourceAuthority` PDA set as the mint authority.
//! This instruction then:
//! 1. Validates the resource_id is in range 0–5.
//! 2. Creates a `ResourceMintInfo` PDA that records the mint address for this resource.
//! 3. Initializes on-chain metadata (name, symbol, URI) via the Token-2022 metadata interface,
//!    signed by the `ResourceAuthority` PDA.

use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;

use crate::{
    constants::{RESOURCE_AUTHORITY_SEED, RESOURCE_MINT_SEED, RESOURCE_COUNT},
    errors::ResourceManagerError,
    state::{ResourceAuthority, ResourceMintInfo},
};

/// Handler: validates resource_id, stores mint info in the PDA, and writes metadata on-chain.
pub fn create_resource_mint_handler(
    ctx: Context<CreateResourceMint>,
    resource_id: u8,
    name: String,
    symbol: String,
    uri: String,
) -> Result<()> {
    require!(resource_id < RESOURCE_COUNT, ResourceManagerError::InvalidResourceId);

    // Store the resource-to-mint mapping in the PDA
    let resource_mint_info = &mut ctx.accounts.resource_mint_info;
    resource_mint_info.resource_id = resource_id;
    resource_mint_info.mint = ctx.accounts.mint.key();
    resource_mint_info.bump = ctx.bumps.resource_mint_info;

    // Build PDA signer seeds so the ResourceAuthority can sign the metadata init
    let seeds = &[
        RESOURCE_AUTHORITY_SEED,
        &[ctx.accounts.resource_authority.bump],
    ];
    let signer_seeds = &[&seeds[..]];

    // Initialize Token-2022 on-chain metadata via the spl_token_metadata_interface.
    // The ResourceAuthority PDA is both the update authority and the metadata authority.
    let init_ix = spl_token_metadata_interface::instruction::initialize(
        &spl_token_2022::id(),
        &ctx.accounts.mint.key(),
        &ctx.accounts.resource_authority.key(),
        &ctx.accounts.mint.key(),
        &ctx.accounts.resource_authority.key(),
        name,
        symbol,
        uri,
    );
    anchor_lang::solana_program::program::invoke_signed(
        &init_ix,
        &[
            ctx.accounts.mint.to_account_info(),
            ctx.accounts.resource_authority.to_account_info(),
        ],
        signer_seeds,
    )?;

    Ok(())
}

/// Accounts required by `create_resource_mint`.
#[derive(Accounts)]
#[instruction(resource_id: u8)]
pub struct CreateResourceMint<'info> {
    /// The global ResourceAuthority PDA; verified by seeds.
    /// Mutable because it may be charged for metadata storage.
    #[account(
        mut,
        seeds = [RESOURCE_AUTHORITY_SEED],
        bump = resource_authority.bump,
    )]
    pub resource_authority: Account<'info, ResourceAuthority>,

    /// CHECK: Token-2022 mint pre-created by the client with MetadataPointer extension.
    /// Validated implicitly when the metadata init instruction succeeds.
    #[account(mut)]
    pub mint: AccountInfo<'info>,

    /// New PDA that records which mint belongs to which resource_id.
    /// Seeds: `["resource_mint", resource_id]`. One per resource type.
    #[account(
        init,
        payer = admin,
        space = ResourceMintInfo::SIZE,
        seeds = [RESOURCE_MINT_SEED, &[resource_id]],
        bump,
    )]
    pub resource_mint_info: Account<'info, ResourceMintInfo>,

    /// Admin signer — must match `resource_authority.admin` (owner check).
    /// Pays for the `ResourceMintInfo` account rent.
    #[account(
        mut,
        constraint = admin.key() == resource_authority.admin @ ResourceManagerError::Unauthorized,
    )]
    pub admin: Signer<'info>,

    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}
