use anchor_lang::prelude::*;

declare_id!("29xzFzcHVF3y1M44psCdP1Wwc4VbjVgtsDg4JkssRYVZ");

#[program]
pub mod search {
    use super::*;

    /// Placeholder instruction so the program builds while search flow is implemented incrementally.
    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
