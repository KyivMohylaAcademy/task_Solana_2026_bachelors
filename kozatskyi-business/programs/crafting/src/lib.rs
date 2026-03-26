use anchor_lang::prelude::*;

declare_id!("G636oPG2NH7DEXMLnqrZPyMZ6exRee3pgnTA5qso1BiV");

#[program]
pub mod crafting {
    use super::*;

    /// Placeholder instruction so the program builds while crafting flow is implemented incrementally.
    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
