use crate::model::{AdminVault, BoxesInstantConfig, CompetitionsConfig};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct AdminSetConfigManager<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        owner = crate::id(),
        seeds = [b"vault"],
        bump,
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

pub fn admin_set_config_manager_impl(
    ctx: Context<AdminSetConfigManager>,
    new_config_manager: Pubkey,
) -> Result<()> {
    if new_config_manager == Pubkey::default() {
        return Err(ProgramError::InvalidArgument.into());
    }

    let is_owner = ctx.accounts.authority.key == &ctx.accounts.program_vault.authority;
    let is_config_manager = ctx.accounts.authority.key == &ctx.accounts.boxes_instant_config.authority;
    if !is_owner && !is_config_manager {
        return Err(ProgramError::IncorrectAuthority.into());
    }

    ctx.accounts.boxes_instant_config.authority = new_config_manager;
    ctx.accounts.competitions_config.authority = new_config_manager;

    Ok(())
}
