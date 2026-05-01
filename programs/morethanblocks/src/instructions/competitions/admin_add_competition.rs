use crate::error::Error;
use crate::model::{CompetitionConfig, CompetitionStatus, CompetitionTickets, CompetitionType, CompetitionsConfig, COMPETITIONS_MAX_WINNERS};
use crate::util::{u32_as_seed, TOKEN_USDC};
use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::UnixTimestamp;

#[derive(Accounts)]
pub struct AdminAddCompetition<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,

        owner = crate::id(),
        seeds = [b"boxes/timed/config"],
        bump,

        has_one = authority,

        realloc = CompetitionsConfig::space(
            competitions_config.competitions.len() + 1
        ),
        realloc::payer = authority,
        realloc::zero = false,
    )]
    pub competitions_config: Account<'info, CompetitionsConfig>,

    #[account(
        init,
        payer = authority,

        owner = crate::id(),
        seeds = [
            b"boxes/timed/".as_ref(),
            // competition index
            &u32_as_seed(competitions_config.competitions.len() as u32),
            b"/tickets",
        ],
        bump,

        space = CompetitionTickets::space(0),
    )]
    pub competition_tickets: Account<'info, CompetitionTickets>,

    pub system_program: Program<'info, System>,
}

pub fn admin_add_competition_impl(
    ctx: Context<AdminAddCompetition>,
    mut new_competition: CompetitionConfig,
) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;
    validate_new_competition(&new_competition, now)?;
    reset_fields(&mut new_competition, now);

    // Append new competition
    let competitions_config = &mut ctx.accounts.competitions_config;
    competitions_config.competitions.push(new_competition);

    Ok(())
}

fn validate_new_competition(
    config: &CompetitionConfig,
    now: UnixTimestamp,
) -> Result<()> {
    require_keys_eq!(
        config.token,
        TOKEN_USDC,
        Error::Token_NotUSDC,
    );

    match &config.type_ {
        CompetitionType::TimeBased(c) => {
            require!(
                c.ends_at > now,
                Error::AdminAddCompetition_InvalidEndsAt,
            );
        }
        CompetitionType::TicketsBased(c) => {
            require!(
                c.total_tickets > 0,
                Error::AdminAddCompetition_InvalidTotalTickets,
            );
            require!(
                config.winners_count <= c.total_tickets,
                Error::AdminAddCompetition_InvalidWinnersCount,
            );
        }
    }

    require!(
        config.winners_count > 0 && config.winners_count <= COMPETITIONS_MAX_WINNERS,
        Error::AdminAddCompetition_InvalidWinnersCount
    );

    Ok(())
}

fn reset_fields(config: &mut CompetitionConfig, now: UnixTimestamp) {
    config.created_at = now;
    config.sold_tickets = 0;
    config.status = CompetitionStatus::Active;
}
