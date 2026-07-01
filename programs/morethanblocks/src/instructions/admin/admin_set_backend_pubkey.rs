use crate::model::{AdminVault, BoxesInstantConfig, CompetitionsConfig};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct AdminSetBackendPubkey<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        owner = crate::id(),
        seeds = [b"vault"],
        bump,

        has_one = authority,
    )]
    pub program_vault: Account<'info, AdminVault>,

    #[account(
        mut,

        owner = crate::id(),
        seeds = [b"boxes/instant/config"],
        bump,
    )]
    pub boxes_instant_config: Account<'info, BoxesInstantConfig>,

    #[account(
        mut,

        owner = crate::id(),
        seeds = [b"boxes/timed/config"],
        bump,
    )]
    pub competitions_config: Account<'info, CompetitionsConfig>,

    pub system_program: Program<'info, System>,
}

pub fn admin_set_backend_pubkey_impl(
    ctx: Context<AdminSetBackendPubkey>,
    new_backend_pubkey: [u8; 32],
) -> Result<()> {
    if new_backend_pubkey == [0; 32] {
        return Err(ProgramError::InvalidArgument.into());
    }

    ctx.accounts.boxes_instant_config.backend_pubkey = new_backend_pubkey;
    ctx.accounts.competitions_config.backend_pubkey = new_backend_pubkey;

    Ok(())
}
