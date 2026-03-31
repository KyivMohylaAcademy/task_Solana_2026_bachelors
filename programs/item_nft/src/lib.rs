use anchor_lang::prelude::*;

declare_id!("EKW1TD3nneUrsX5DvVusJZVrmv85356xLdj4xDq6Njkp");

#[program]
pub mod item_nft {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
