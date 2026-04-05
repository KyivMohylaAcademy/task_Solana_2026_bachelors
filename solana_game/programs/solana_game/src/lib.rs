use anchor_lang::prelude::*;

declare_id!("6R52PgNcF9nxuS6KDcy8Hg61yDwxXVmbRYHHuUwCNpKP");

#[program]
pub mod solana_game {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
