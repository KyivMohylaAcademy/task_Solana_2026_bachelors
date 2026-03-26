use anchor_lang::prelude::*;

declare_id!("93UReHmSA8sczSP1wjAPniSNuYkjErNaPxj1jkNbdfgU");

#[program]
pub mod item_nft {
    use super::*;

    /// Placeholder instruction so the program builds while NFT flow is implemented incrementally.
    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
