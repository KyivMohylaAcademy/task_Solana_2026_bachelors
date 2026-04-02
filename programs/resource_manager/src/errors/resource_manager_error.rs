use anchor_lang::prelude::*;

#[error_code]
pub enum ResourceManagerError {
    #[msg("Invalid resource type.")]
    InvalidResourceType,

    #[msg("Provided mint does not match the selected resource type.")]
    InvalidResourceMint,

    #[msg("Amount must be greater than zero.")]
    InvalidAmount,

    #[msg("Invalid search program.")]
    InvalidSearchProgram,
}