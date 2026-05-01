use crate::error::Error;
use crate::model::{CompetitionStatus, CompetitionStatusFinalized, CompetitionType, CompetitionsConfig};
use anchor_lang::prelude::*;
use orao_solana_vrf::cpi::accounts::RequestV2;
use orao_solana_vrf::program::OraoVrf;
use orao_solana_vrf::state::NetworkState;
use orao_solana_vrf::CONFIG_ACCOUNT_SEED;
use orao_solana_vrf::RANDOMNESS_ACCOUNT_SEED;

#[derive(Accounts)]
#[instruction(competition_index: u32, force: [u8; 32])]
pub struct AdminFinalizeCompetition<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    /// CHECK:
    #[account(
        mut,
        seeds = [RANDOMNESS_ACCOUNT_SEED, &force],
        seeds::program = orao_solana_vrf::ID,
        bump,
    )]
    pub orao_random: AccountInfo<'info>,

    #[account(
        mut,

        owner = crate::id(),
        seeds = [b"boxes/timed/config"],
        bump,

        has_one = authority,
    )]
    pub competitions_config: Account<'info, CompetitionsConfig>,

    /// CHECK:
    #[account(mut)]
    pub orao_treasury: AccountInfo<'info>,
    #[account(
        mut,
        seeds = [CONFIG_ACCOUNT_SEED],
        seeds::program = orao_solana_vrf::ID,
        bump,
    )]
    pub orao_config: Account<'info, NetworkState>,
    pub orao_vrf: Program<'info, OraoVrf>,

    pub system_program: Program<'info, System>,
}

pub fn admin_finalize_competition_impl(
    ctx: Context<AdminFinalizeCompetition>,
    competition_index: u32,
    force: [u8; 32],
) -> Result<()> {
    let competitions = &mut ctx.accounts.competitions_config;
    let competition = &mut competitions.competitions[competition_index as usize];

    require!(
        matches!(competition.status, CompetitionStatus::Active),
        Error::AdminFinalizeCompetition_AlreadyFinalized,
    );

    match &competition.type_ {
        CompetitionType::TimeBased(c) => {
            let now = Clock::get()?.unix_timestamp;
            require!(
                now > c.ends_at,
                Error::AdminFinalizeCompetition_TooEarlyToFinalize,
            );
        }
        CompetitionType::TicketsBased(_) => {
            // We do not require that `sold_tickets > 0`.
            // Because there can be N tickets sold on EVM, and 0 tickets sold on Solana.
        }
    }

    competition.status = CompetitionStatus::Finalized(CompetitionStatusFinalized {
        results_force: force,
    });

    request_random_number(ctx, force)?;

    Ok(())
}

fn request_random_number(
    ctx: Context<AdminFinalizeCompetition>,
    force: [u8; 32],
) -> Result<()> {
    let cpi_program = ctx.accounts.orao_vrf.to_account_info();
    let cpi_accounts = RequestV2 {
        payer: ctx.accounts.authority.to_account_info(),
        network_state: ctx.accounts.orao_config.to_account_info(),
        treasury: ctx.accounts.orao_treasury.to_account_info(),
        request: ctx.accounts.orao_random.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    orao_solana_vrf::cpi::request_v2(cpi_ctx, force)
}
