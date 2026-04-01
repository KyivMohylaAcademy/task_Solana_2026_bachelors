use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Burn, Mint, MintTo, TokenAccount, TokenInterface};

declare_id!("FYcbrKztS9kxjW949dS5ET1asBVRaTg2Hgp9J2R3cKbZ");

pub const ITEM_METADATA_SEED: &[u8] = b"item_metadata";
pub const ITEM_MINT_AUTHORITY_SEED: &[u8] = b"item_mint_authority";
pub const CALLER_AUTHORITY_SEED: &[u8] = b"caller_authority";

#[program]
pub mod item_nft {
    use super::*;

    /// Creates a single-supply item NFT and tracks it in program-owned metadata.
    pub fn create_item(ctx: Context<CreateItem>, item_type: u8) -> Result<()> {
        require!(item_type < 4, ItemNftError::InvalidItemType);

        let expected_caller_authority = Pubkey::find_program_address(
            &[CALLER_AUTHORITY_SEED],
            &ctx.accounts.caller_program.key(),
        )
        .0;
        require_keys_eq!(
            expected_caller_authority,
            ctx.accounts.caller_authority.key(),
            ItemNftError::InvalidCallerAuthority
        );
        require!(ctx.accounts.caller_authority.is_signer, ItemNftError::MissingCallerSignature);

        let signer_seeds: &[&[u8]] = &[ITEM_MINT_AUTHORITY_SEED, &[ctx.bumps.item_mint_authority]];
        let cpi_accounts = MintTo {
            mint: ctx.accounts.item_mint.to_account_info(),
            to: ctx.accounts.owner_item_token_account.to_account_info(),
            authority: ctx.accounts.item_mint_authority.to_account_info(),
        };
        let signer_binding = [signer_seeds];
        let cpi_context = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            &signer_binding,
        );
        token_interface::mint_to(cpi_context, 1)?;

        let metadata = &mut ctx.accounts.item_metadata;
        metadata.item_type = item_type;
        metadata.owner = ctx.accounts.owner.key();
        metadata.mint = ctx.accounts.item_mint.key();
        metadata.bump = ctx.bumps.item_metadata;
        Ok(())
    }

    /// Burns an item NFT during marketplace sale and closes its metadata PDA.
    pub fn burn_item(ctx: Context<BurnItem>) -> Result<()> {
        let expected_caller_authority = Pubkey::find_program_address(
            &[CALLER_AUTHORITY_SEED],
            &ctx.accounts.caller_program.key(),
        )
        .0;
        require_keys_eq!(
            expected_caller_authority,
            ctx.accounts.caller_authority.key(),
            ItemNftError::InvalidCallerAuthority
        );
        require!(ctx.accounts.caller_authority.is_signer, ItemNftError::MissingCallerSignature);
        require_keys_eq!(ctx.accounts.item_metadata.owner, ctx.accounts.owner.key(), ItemNftError::InvalidOwner);
        require_keys_eq!(ctx.accounts.item_metadata.mint, ctx.accounts.item_mint.key(), ItemNftError::InvalidMint);
        require_keys_eq!(
            ctx.accounts.owner_item_token_account.owner,
            ctx.accounts.owner.key(),
            ItemNftError::InvalidOwner
        );

        let cpi_accounts = Burn {
            mint: ctx.accounts.item_mint.to_account_info(),
            from: ctx.accounts.owner_item_token_account.to_account_info(),
            authority: ctx.accounts.owner.to_account_info(),
        };
        let cpi_context = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        token_interface::burn(cpi_context, 1)
    }
}

/// Lightweight on-chain item metadata required by the homework spec.
#[account]
pub struct ItemMetadata {
    pub item_type: u8,
    pub owner: Pubkey,
    pub mint: Pubkey,
    pub bump: u8,
}

impl ItemMetadata {
    pub const SPACE: usize = 1 + 32 + 32 + 1;
}

#[derive(Accounts)]
pub struct CreateItem<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub owner: SystemAccount<'info>,
    #[account(executable)]
    /// CHECK: Executable calling program.
    pub caller_program: UncheckedAccount<'info>,
    /// CHECK: PDA signer derived by the calling program.
    pub caller_authority: UncheckedAccount<'info>,
    #[account(
        seeds = [ITEM_MINT_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: PDA signer used as mint authority for item NFTs.
    pub item_mint_authority: UncheckedAccount<'info>,
    #[account(mut)]
    pub item_mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(
        mut,
        constraint = owner_item_token_account.owner == owner.key() @ ItemNftError::InvalidOwner,
        constraint = owner_item_token_account.mint == item_mint.key() @ ItemNftError::InvalidMint
    )]
    pub owner_item_token_account: Box<InterfaceAccount<'info, TokenAccount>>,
    #[account(
        init,
        payer = payer,
        seeds = [ITEM_METADATA_SEED, item_mint.key().as_ref()],
        bump,
        space = 8 + ItemMetadata::SPACE
    )]
    pub item_metadata: Box<Account<'info, ItemMetadata>>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct BurnItem<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(executable)]
    /// CHECK: Executable calling program.
    pub caller_program: UncheckedAccount<'info>,
    /// CHECK: PDA signer derived by the calling program.
    pub caller_authority: UncheckedAccount<'info>,
    #[account(
        mut,
        close = owner,
        seeds = [ITEM_METADATA_SEED, item_mint.key().as_ref()],
        bump = item_metadata.bump
    )]
    pub item_metadata: Box<Account<'info, ItemMetadata>>,
    #[account(mut)]
    pub item_mint: Box<InterfaceAccount<'info, Mint>>,
    #[account(mut)]
    pub owner_item_token_account: Box<InterfaceAccount<'info, TokenAccount>>,
    pub token_program: Interface<'info, TokenInterface>,
}

#[error_code]
pub enum ItemNftError {
    #[msg("Only the authorized calling program may manage item NFTs.")]
    InvalidCallerAuthority,
    #[msg("The caller PDA must be a signer.")]
    MissingCallerSignature,
    #[msg("Invalid item type.")]
    InvalidItemType,
    #[msg("The supplied owner does not match item metadata.")]
    InvalidOwner,
    #[msg("The supplied mint does not match item metadata.")]
    InvalidMint,
}
