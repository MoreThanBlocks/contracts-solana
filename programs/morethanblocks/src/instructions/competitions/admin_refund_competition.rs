use crate::error::Error;
use crate::model::{AdminVault, CompetitionStatus, CompetitionStatusRefunded, CompetitionsConfig};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct AdminRefundCompetition<'info> {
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
        seeds = [b"boxes/timed/config"],
        bump,
    )]
    pub competitions_config: Account<'info, CompetitionsConfig>,

    pub system_program: Program<'info, System>,
}

pub fn admin_refund_competition_impl(
    ctx: Context<AdminRefundCompetition>,
    competition_index: u32,
) -> Result<()> {
    let competitions = &mut ctx.accounts.competitions_config;
    let competition = &mut competitions.competitions[competition_index as usize];

    require!(
        matches!(competition.status, CompetitionStatus::Active),
        Error::AdminRefundCompetition_InvalidStatus,
    );

    let refund_count = if competition.price == 0 {
        competition.sold_tickets
    } else {
        0
    };
    competition.status = CompetitionStatus::Refunded(CompetitionStatusRefunded { refund_count });

    Ok(())
}
