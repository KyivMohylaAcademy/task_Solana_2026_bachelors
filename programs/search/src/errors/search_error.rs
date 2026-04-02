use anchor_lang::prelude::*;

#[error_code]
pub enum SearchError {
    #[msg("Search is available only once every 60 seconds.")]
    SearchCooldown,

    #[msg("No pending search rewards to claim.")]
    NoPendingRewards,

    #[msg("Invalid reward index.")]
    InvalidRewardIndex,

    #[msg("This reward slot has already been claimed.")]
    RewardAlreadyClaimed,

    #[msg("Invalid rolled resource id.")]
    InvalidRoll,
}