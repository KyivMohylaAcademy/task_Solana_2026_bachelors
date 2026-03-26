use anchor_lang::prelude::*;

declare_id!("HJp4Mdz6KSffVHLFVppmAX4EmRni7YFWrMxVpp1b6E3B");

#[program]
pub mod magic_token {
    use super::*;

    /// Placeholder instruction so the program builds while token mint flow is implemented incrementally.
    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
