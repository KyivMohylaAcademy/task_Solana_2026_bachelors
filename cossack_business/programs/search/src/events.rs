use anchor_lang::prelude::*;

#[event]
pub struct SearchEvent {
    /// The wallet that triggered the search.
    pub user: Pubkey,
    /// The three resource IDs that were found.
    pub found_resources: [u8; 3],
    /// Unix timestamp when the search occurred.
    pub timestamp: i64,
}