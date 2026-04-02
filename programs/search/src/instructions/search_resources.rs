use anchor_lang::prelude::*;
use crate::constants::seeds::PLAYER_SEED;
use crate::errors::SearchError;
use crate::state::Player;

pub fn search_resources_handler(ctx: Context<SearchResources>) -> Result<()> {
    let player = &mut ctx.accounts.player;
    let clock = Clock::get()?;
    let now = clock.unix_timestamp;

    if player.last_search_timestamp != 0 && now - player.last_search_timestamp < 60 {
        return err!(SearchError::SearchCooldown);
    }

    let rolls = generate_resource_rolls(&player.owner, now);

    player.last_rolls = rolls;
    player.last_search_timestamp = now;
    player.pending_rewards = true;
    player.claim_mask = 0b111;

    Ok(())
}

fn generate_resource_rolls(owner: &Pubkey, now: i64) -> [u8; 3] {
    let bytes = owner.to_bytes();

    let r1 = ((now as u64 + bytes[0] as u64 + bytes[7] as u64) % 6) as u8;
    let r2 = (((now as u64) * 3 + bytes[11] as u64 + bytes[19] as u64) % 6) as u8;
    let r3 = (((now as u64) * 7 + bytes[23] as u64 + bytes[31] as u64) % 6) as u8;

    [r1, r2, r3]
}

#[derive(Accounts)]
pub struct SearchResources<'info> {
    #[account(
        mut,
        seeds = [PLAYER_SEED, owner.key().as_ref()],
        bump = player.bump,
        has_one = owner
    )]
    pub player: Account<'info, Player>,
    pub owner: Signer<'info>,
}