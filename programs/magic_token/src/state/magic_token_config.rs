use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct MagicTokenConfig {
    pub admin: Pubkey,
    pub magic_token_mint: Pubkey,
    pub bump: u8,
}