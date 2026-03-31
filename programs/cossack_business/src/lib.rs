use anchor_lang::prelude::*;

declare_id!("3ccfoHHMhicqFtigGMDtM6SH4Yu1YhmbYnC1V2jCVq24");

#[program]
pub mod cossack_business {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
