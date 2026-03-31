use anchor_lang::prelude::*;

declare_id!("GdAymZG3xrSA27iZ2na52hbU29yBN2S6WX5jNhJMatp");

pub const SEARCH_COOLDOWN: i64 = 60; // секунди

#[program]
pub mod search {
    use super::*;

    /// Реєстрація гравця (створення Player PDA)
    pub fn register_player(ctx: Context<RegisterPlayer>) -> Result<()> {
        let player = &mut ctx.accounts.player_account;
        player.owner = ctx.accounts.player.key();
        player.last_search_timestamp = 0;
        player.bump = ctx.bumps.player_account;
        Ok(())
    }

    /// Пошук ресурсів — генерує 3 псевдо-випадкових ресурси раз на 60 секунд
    pub fn search_resources(ctx: Context<SearchResources>) -> Result<()> {
        let player_account = &mut ctx.accounts.player_account;
        let clock = Clock::get()?;
        let now = clock.unix_timestamp;

        // Перевірка таймера
        require!(
            now - player_account.last_search_timestamp >= SEARCH_COOLDOWN,
            SearchError::SearchOnCooldown
        );

        // Псевдо-випадковість на основі slot hash
        let slot = clock.slot;
        let resources = generate_resources(slot, ctx.accounts.player.key());

        player_account.last_search_timestamp = now;
        player_account.pending_resources = resources;

        emit!(SearchCompleted {
            player: ctx.accounts.player.key(),
            resources,
            timestamp: now,
        });

        Ok(())
    }
}

/// Генерація 3 ресурсів на основі псевдо-випадковості
fn generate_resources(slot: u64, player: Pubkey) -> [u8; 3] {
    let seed = slot ^ u64::from_le_bytes(player.to_bytes()[..8].try_into().unwrap());
    [
        (seed % 6) as u8,
        ((seed >> 8) % 6) as u8,
        ((seed >> 16) % 6) as u8,
    ]
}

// Акаунти

#[derive(Accounts)]
pub struct RegisterPlayer<'info> {
    #[account(
        init,
        payer = player,
        space = 8 + PlayerAccount::INIT_SPACE,
        seeds = [b"player", player.key().as_ref()],
        bump,
    )]
    pub player_account: Account<'info, PlayerAccount>,

    #[account(mut)]
    pub player: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SearchResources<'info> {
    #[account(
        mut,
        seeds = [b"player", player.key().as_ref()],
        bump = player_account.bump,
        constraint = player_account.owner == player.key() @ SearchError::Unauthorized,
    )]
    pub player_account: Account<'info, PlayerAccount>,

    pub player: Signer<'info>,
}

// Стани

#[account]
#[derive(InitSpace)]
pub struct PlayerAccount {
    pub owner: Pubkey,
    pub last_search_timestamp: i64,
    pub pending_resources: [u8; 3],
    pub bump: u8,
}

// Помилки

#[error_code]
pub enum SearchError {
    #[msg("Пошук ще на кулдауні (60 секунд)")]
    SearchOnCooldown,
    #[msg("Доступ заборонено")]
    Unauthorized,
}

// Події

#[event]
pub struct SearchCompleted {
    pub player: Pubkey,
    pub resources: [u8; 3],
    pub timestamp: i64,
}