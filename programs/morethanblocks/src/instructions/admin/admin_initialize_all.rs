use crate::model::{AdminVault, BoxesInstantConfig, BoxesInstantDraws, CompetitionsConfig};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct AdminInitializeAll<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init,
        payer = user,

        owner = crate::id(),
        seeds = [b"vault"],
        bump,

        space = AdminVault::SPACE,
    )]
    pub program_vault: Account<'info, AdminVault>,

    #[account(
        init,
        payer = user,

        owner = crate::id(),
        seeds = [b"boxes/instant/config"],
        bump,

        space = BoxesInstantConfig::space(0),
    )]
    pub boxes_instant_config: Account<'info, BoxesInstantConfig>,

    #[account(
        init,
        payer = user,

        owner = crate::id(),
        seeds = [b"boxes/instant/draws"],
        bump,

        space = BoxesInstantDraws::space(0),
    )]
    pub boxes_instant_draws: Account<'info, BoxesInstantDraws>,

    #[account(
        init,
        payer = user,

        owner = crate::id(),
        seeds = [b"boxes/timed/config"],
        bump,

        space = CompetitionsConfig::space(0),
    )]
    pub competitions_config: Account<'info, CompetitionsConfig>,

    pub system_program: Program<'info, System>,
}

pub fn admin_initialize_all_impl(
    ctx: Context<AdminInitializeAll>,
    authority: Pubkey,
    backend_pubkey: [u8; 32],
) -> Result<()> {
    if authority == Pubkey::default() {
        return Err(ProgramError::InvalidArgument.into());
    }

    ctx.accounts.program_vault.authority = authority;

    ctx.accounts.boxes_instant_config.authority = authority;
    ctx.accounts.boxes_instant_config.backend_pubkey = backend_pubkey;

    ctx.accounts.competitions_config.authority = authority;
    ctx.accounts.competitions_config.backend_pubkey = backend_pubkey;

    Ok(())
}
