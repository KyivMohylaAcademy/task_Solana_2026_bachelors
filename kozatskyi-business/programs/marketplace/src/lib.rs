use anchor_lang::prelude::*;

declare_id!("9V4twoe4BPyb7k6DbmfvMG9V2h6dLWZ7wngxos2pXj2");

#[program]
pub mod marketplace {
    use super::*;

    /// Placeholder instruction so the program builds while marketplace flow is implemented incrementally.
    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
