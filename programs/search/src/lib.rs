use anchor_lang::{
    prelude::*,
    solana_program::hash::hashv,
};
use anchor_spl::token_interface::TokenInterface;
use resource_manager::{
    self,
    cpi::accounts::MintResource,
    program::ResourceManager,
    CALLER_AUTHORITY_SEED,
    GAME_CONFIG_SEED,
    GameConfig,
    RESOURCE_MINT_AUTHORITY_SEED,
};

declare_id!("AnWj99hEqzP7jS7LEcmTS1uLmMuF7ujmEFbRByH5zdte");

pub const PLAYER_SEED: &[u8] = b"player";
pub const SEARCH_COOLDOWN_SECONDS: i64 = 60;

#[program]
pub mod search {
    use super::*;

    /// Generates three resource drops for a player if the 60-second cooldown has expired.
    pub fn search_resources(ctx: Context<SearchResources>) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        if ctx.accounts.player.owner == Pubkey::default() {
            ctx.accounts.player.owner = ctx.accounts.owner.key();
            ctx.accounts.player.bump = ctx.bumps.player;
        }

        require_keys_eq!(
            ctx.accounts.player.owner,
            ctx.accounts.owner.key(),
            SearchError::InvalidPlayerOwner
        );
        if ctx.accounts.player.last_search_timestamp != 0 {
            require!(
                now - ctx.accounts.player.last_search_timestamp >= SEARCH_COOLDOWN_SECONDS,
                SearchError::CooldownActive
            );
        }

        let entropy = hashv(&[
            ctx.accounts.owner.key().as_ref(),
            &now.to_le_bytes(),
            &Clock::get()?.slot.to_le_bytes(),
        ])
        .to_bytes();

        for byte in entropy.iter().take(3) {
            mint_selected_resource(&ctx, *byte % 6)?;
        }

        ctx.accounts.player.last_search_timestamp = now;
        Ok(())
    }
}

fn mint_selected_resource(ctx: &Context<SearchResources>, resource_id: u8) -> Result<()> {
    let mint_index = usize::from(resource_id) * 2;
    let resource_mint = ctx.remaining_accounts
        .get(mint_index)
        .ok_or(SearchError::MissingRemainingAccount)?
        .clone();
    let destination_token_account = ctx.remaining_accounts
        .get(mint_index + 1)
        .ok_or(SearchError::MissingRemainingAccount)?
        .clone();

    let cpi_program = ctx.accounts.resource_manager_program.to_account_info();
    let cpi_accounts = MintResource {
        game_config: ctx.accounts.game_config.to_account_info(),
        caller_program: ctx.accounts.search_program.to_account_info(),
        caller_authority: ctx.accounts.caller_authority.to_account_info(),
        resource_mint_authority: ctx.accounts.resource_mint_authority.to_account_info(),
        resource_mint,
        destination_token_account,
        token_program: ctx.accounts.token_program.to_account_info(),
    };

    let signer_seeds: &[&[u8]] = &[CALLER_AUTHORITY_SEED, &[ctx.bumps.caller_authority]];
    let signer_binding = [signer_seeds];
    let cpi_context = CpiContext::new_with_signer(cpi_program, cpi_accounts, &signer_binding);
    resource_manager::cpi::mint_resource(cpi_context, resource_id, 1)
}

/// Player cooldown account defined in the homework specification.
#[account]
pub struct Player {
    pub owner: Pubkey,
    pub last_search_timestamp: i64,
    pub bump: u8,
}

impl Player {
    pub const SPACE: usize = 32 + 8 + 1;
}

#[derive(Accounts)]
pub struct SearchResources<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init_if_needed,
        payer = owner,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump,
        space = 8 + Player::SPACE
    )]
    pub player: Account<'info, Player>,
    #[account(
        mut,
        seeds = [GAME_CONFIG_SEED],
        bump = game_config.bump,
        seeds::program = resource_manager_program.key()
    )]
    pub game_config: Account<'info, GameConfig>,
    #[account(executable, address = crate::ID)]
    /// CHECK: Current program account used by CPI authorization.
    pub search_program: UncheckedAccount<'info>,
    #[account(
        seeds = [CALLER_AUTHORITY_SEED],
        bump
    )]
    /// CHECK: PDA signer derived from this program id.
    pub caller_authority: UncheckedAccount<'info>,
    #[account(
        seeds = [RESOURCE_MINT_AUTHORITY_SEED],
        bump,
        seeds::program = resource_manager_program.key()
    )]
    /// CHECK: External PDA used as the resource mint authority.
    pub resource_mint_authority: UncheckedAccount<'info>,
    pub resource_manager_program: Program<'info, ResourceManager>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

#[error_code]
pub enum SearchError {
    #[msg("The player PDA belongs to another owner.")]
    InvalidPlayerOwner,
    #[msg("Search is still on cooldown.")]
    CooldownActive,
    #[msg("Missing mint or token account in remaining accounts.")]
    MissingRemainingAccount,
}
