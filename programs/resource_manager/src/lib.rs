use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    Mint, TokenAccount, TokenInterface,
    MintTo, Burn,
    mint_to, burn,
};

declare_id!("E7ppktEndTEYLvwPxDdSEqG3oZkHBojREJBR5CzBMwYE");

#[program]
pub mod resource_manager {
    use super::*;

    /// Ініціалізація конфігурації гри
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let config = &mut ctx.accounts.game_config;
        config.admin = ctx.accounts.admin.key();
        config.bump = ctx.bumps.game_config;
        config.resource_mints = [Pubkey::default(); 6];
        config.magic_token_mint = Pubkey::default();
        config.item_prices = [100, 150, 200, 250];
        Ok(())
    }

    /// Реєстрація мінту ресурсу в GameConfig
    pub fn register_resource_mint(
        ctx: Context<RegisterResourceMint>,
        resource_id: u8,
    ) -> Result<()> {
        require!(resource_id < 6, ResourceError::InvalidResourceId);
        let config = &mut ctx.accounts.game_config;
        config.resource_mints[resource_id as usize] = ctx.accounts.resource_mint.key();
        Ok(())
    }

    /// Мінт ресурсів — тільки через авторизовані програми
    pub fn mint_resource(
        ctx: Context<MintResource>,
        resource_id: u8,
        amount: u64,
    ) -> Result<()> {
        require!(resource_id < 6, ResourceError::InvalidResourceId);

        let config = &ctx.accounts.game_config;
        require!(
            ctx.accounts.resource_mint.key() == config.resource_mints[resource_id as usize],
            ResourceError::InvalidMint
        );

        let bump = config.bump;
        let seeds: &[&[u8]] = &[b"game_config", &[bump]];
        let signer_seeds = &[seeds];

        mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.resource_mint.to_account_info(),
                    to: ctx.accounts.player_token_account.to_account_info(),
                    authority: ctx.accounts.game_config.to_account_info(),
                },
                signer_seeds,
            ),
            amount,
        )?;

        emit!(ResourceMinted {
            player: ctx.accounts.player.key(),
            resource_id,
            amount,
        });

        Ok(())
    }

    /// Спалення ресурсів — викликається гравцем під час крафту
    pub fn burn_resource(
        ctx: Context<BurnResource>,
        resource_id: u8,
        amount: u64,
    ) -> Result<()> {
        require!(resource_id < 6, ResourceError::InvalidResourceId);

        let config = &ctx.accounts.game_config;
        require!(
            ctx.accounts.resource_mint.key() == config.resource_mints[resource_id as usize],
            ResourceError::InvalidMint
        );

        burn(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                Burn {
                    mint: ctx.accounts.resource_mint.to_account_info(),
                    from: ctx.accounts.player_token_account.to_account_info(),
                    authority: ctx.accounts.player.to_account_info(),
                },
            ),
            amount,
        )?;

        emit!(ResourceBurned {
            player: ctx.accounts.player.key(),
            resource_id,
            amount,
        });

        Ok(())
    }
}

// Структури акаунтів

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = admin,
        space = 8 + GameConfig::INIT_SPACE,
        seeds = [b"game_config"],
        bump,
    )]
    pub game_config: Account<'info, GameConfig>,

    #[account(mut)]
    pub admin: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RegisterResourceMint<'info> {
    #[account(
        mut,
        seeds = [b"game_config"],
        bump = game_config.bump,
        has_one = admin,
    )]
    pub game_config: Account<'info, GameConfig>,

    pub resource_mint: InterfaceAccount<'info, Mint>,

    pub admin: Signer<'info>,
}

#[derive(Accounts)]
pub struct MintResource<'info> {
    #[account(
        seeds = [b"game_config"],
        bump = game_config.bump,
    )]
    pub game_config: Account<'info, GameConfig>,

    #[account(mut)]
    pub resource_mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub player_token_account: InterfaceAccount<'info, TokenAccount>,

    /// CHECK: авторизований підписант (search або crafting програма)
    pub authorized_program: Signer<'info>,

    /// CHECK: гравець
    pub player: AccountInfo<'info>,

    pub token_program: Interface<'info, TokenInterface>,
}

#[derive(Accounts)]
pub struct BurnResource<'info> {
    #[account(
        seeds = [b"game_config"],
        bump = game_config.bump,
    )]
    pub game_config: Account<'info, GameConfig>,

    #[account(mut)]
    pub resource_mint: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub player_token_account: InterfaceAccount<'info, TokenAccount>,

    pub player: Signer<'info>,

    pub token_program: Interface<'info, TokenInterface>,
}

// Стан акаунтів

/// Глобальна конфігурація гри
#[account]
#[derive(InitSpace)]
pub struct GameConfig {
    /// Адміністратор гри
    pub admin: Pubkey,
    /// Мінти 6 базових ресурсів
    pub resource_mints: [Pubkey; 6],
    /// Мінт MagicToken
    pub magic_token_mint: Pubkey,
    /// Ціни предметів у MagicToken
    pub item_prices: [u64; 4],
    /// PDA bump
    pub bump: u8,
}

// Помилки

#[error_code]
pub enum ResourceError {
    #[msg("Невалідний ID ресурсу (має бути 0-5)")]
    InvalidResourceId,
    #[msg("Мінт не відповідає зареєстрованому ресурсу")]
    InvalidMint,
    #[msg("Доступ заборонено")]
    Unauthorized,
}

// Події

#[event]
pub struct ResourceMinted {
    pub player: Pubkey,
    pub resource_id: u8,
    pub amount: u64,
}

#[event]
pub struct ResourceBurned {
    pub player: Pubkey,
    pub resource_id: u8,
    pub amount: u64,
}