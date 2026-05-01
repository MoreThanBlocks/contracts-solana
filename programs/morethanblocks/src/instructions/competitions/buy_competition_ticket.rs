use crate::error::Error;
use crate::instructions::BUY_COMPETITION_TICKET_OPCODE;
use crate::model::{CompetitionConfig, CompetitionStatus, CompetitionTicket, CompetitionTickets, CompetitionType, CompetitionsConfig};
use crate::util;
use crate::util::u32_as_seed;
use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::UnixTimestamp;
use anchor_lang::solana_program::instruction::Instruction;
use anchor_lang::solana_program::sysvar::instructions::{load_current_index_checked, load_instruction_at_checked};
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};

#[derive(Accounts)]
#[instruction(
    competition_index: u32,
    tickets_count: u8,
)]
pub struct BuyCompetitionTicket<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,

        owner = crate::id(),
        seeds = [
            b"boxes/timed/".as_ref(),
            &u32_as_seed(competition_index),
            b"/tickets",
        ],
        bump,

        realloc = CompetitionTickets::space(
            competition_tickets.tickets.len() + (tickets_count as usize)
        ),
        realloc::payer = user,
        realloc::zero = false,
    )]
    pub competition_tickets: Account<'info, CompetitionTickets>,

    #[account(
        mut,

        owner = crate::id(),
        seeds = [b"boxes/timed/config"],
        bump,
    )]
    pub competitions_config: Account<'info, CompetitionsConfig>,

    // Optional for free competitions
    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = user,
        associated_token::token_program = token_program,
    )]
    pub token_user_account: Option<Account<'info, TokenAccount>>,
    #[account(
        init_if_needed,
        payer = user,
        associated_token::mint = token_mint,
        associated_token::authority = program_vault,
        associated_token::token_program = token_program,
    )]
    pub token_program_account: Account<'info, TokenAccount>,
    /// CHECK:
    /// Owner of `token_program_account` (ATA)
    #[account(seeds = [b"vault"], bump)]
    pub program_vault: UncheckedAccount<'info>,
    pub token_mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,

    /// CHECK:
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    pub ix_sysvar: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct BuyTicketRequest {
    pub opcode: u32,
    pub user: Pubkey,
    pub competition_index: u32,
    /// Also used to prevent replay attacks.
    pub tickets_indexes: Vec<u32>,
    /// Until what time this purchase request is valid (Unix timestamp, seconds)
    pub valid_until: i64,
}

pub fn buy_competition_ticket_impl(
    mut ctx: Context<BuyCompetitionTicket>,
    competition_index: u32,
    tickets_count: u8,
) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;

    let competitions = &ctx.accounts.competitions_config;
    let competition = competitions.get_competition(competition_index, &ctx.accounts.token_mint)?;

    let tickets_indexes = enforce_website_only_purchase(&ctx, competition_index, competition, tickets_count, now)?;

    pay_for_ticket(&ctx, competition, &tickets_indexes)?;
    update_pdas(&mut ctx, competition_index, &tickets_indexes, now)?;
    Ok(())
}

fn enforce_website_only_purchase(
    ctx: &Context<BuyCompetitionTicket>,
    competition_index: u32,
    competition: &CompetitionConfig,
    tickets_count: u8,
    now: UnixTimestamp,
) -> Result<Vec<u32>> {
    let buy_request = verify_backend_signature(ctx)?;
    validate_buy_request(ctx, &buy_request, competition_index, competition, tickets_count, now)?;
    Ok(buy_request.tickets_indexes)
}

fn verify_backend_signature(ctx: &Context<BuyCompetitionTicket>) -> Result<BuyTicketRequest> {
    // Determine Ed25519Program instruction index
    let current_index = load_current_index_checked(&ctx.accounts.ix_sysvar)?;
    require_neq!(current_index, 0);
    let previous_index = (current_index - 1) as usize;

    // Get what should be the Ed25519Program instruction
    let ix: Instruction = load_instruction_at_checked(previous_index, &ctx.accounts.ix_sysvar)?;

    let backend_pubkey = &ctx.accounts.competitions_config.backend_pubkey;

    // Check that ix is what we expect to have been sent
    util::read_backend_request_from_ed25519_ix(&ix, backend_pubkey)
}

fn validate_buy_request(
    ctx: &Context<BuyCompetitionTicket>,
    request: &BuyTicketRequest,
    competition_index: u32,
    competition: &CompetitionConfig,
    expected_tickets_count: u8,
    now: UnixTimestamp,
) -> Result<()> {
    require_eq!(
        request.opcode,
        BUY_COMPETITION_TICKET_OPCODE,
        Error::BuyCompetitionTicket_InvalidRequest,
    );

    require_keys_eq!(
        request.user,
        ctx.accounts.user.key(),
        Error::BuyCompetitionTicket_InvalidRequest,
    );

    require_eq!(
        request.competition_index,
        competition_index,
        Error::BuyCompetitionTicket_InvalidRequest,
    );

    require!(
        now <= request.valid_until,
        Error::BuyCompetitionTicket_RequestExpired,
    );
    if let CompetitionType::TimeBased(c) = &competition.type_ {
        require!(now <= c.ends_at, Error::BuyCompetitionTicket_CompetitionEnded);
    }

    require!(
        matches!(competition.status, CompetitionStatus::Active),
        Error::BuyCompetitionTicket_CompetitionFinalized,
    );

    let buy_tickets_count = request.tickets_indexes.len();
    require!(
        buy_tickets_count == (expected_tickets_count as usize)
        && 0 < buy_tickets_count
        && (
            buy_tickets_count <= competition.max_buy_tickets_per_tx as usize
            || competition.max_buy_tickets_per_tx == 0
        ),
        Error::BuyCompetitionTicket_InvalidBuyTicketCount,
    );

    // Tickets must be unique. We check that they are sorted.
    // Sorting should be done on backend.
    for i in 1..request.tickets_indexes.len() {
        let prev_ticket_index = request.tickets_indexes[i - 1];
        let curr_ticket_index = request.tickets_indexes[i];
        require!(
            prev_ticket_index < curr_ticket_index,
            Error::BuyCompetitionTicket_InvalidRequest,
        );
    }

    let tickets = &ctx.accounts.competition_tickets;
    for &ticket_index in &request.tickets_indexes {
        if let CompetitionType::TicketsBased(c) = &competition.type_ {
            require!(
                ticket_index < c.total_tickets,
                Error::BuyCompetitionTicket_InvalidRequest,
            );
        }

        let already_sold = tickets
            .tickets
            .iter()
            .any(|ticket| ticket.ticket_index == ticket_index);
        require!(!already_sold, Error::BuyCompetitionTicket_TicketAlreadySold);
    }

    Ok(())
}

fn pay_for_ticket(
    ctx: &Context<BuyCompetitionTicket>,
    competition: &CompetitionConfig,
    tickets_indexes: &[u32],
) -> Result<()> {
    if competition.price == 0 {
        return Ok(());
    }

    let ticket_cost = competition.price;
    let buy_tickets_count = tickets_indexes.len();
    let total_tickets_cost = ticket_cost
        .checked_mul(buy_tickets_count as u64)
        .ok_or(Error::BuyCompetitionTicket_InvalidBuyTicketCount)?;
    util::spl_transfer(
        ctx.accounts.token_user_account.as_ref().unwrap(),
        ctx.accounts.user.to_account_info(),
        &ctx.accounts.token_program_account,
        total_tickets_cost,
        &[],
        &ctx.accounts.token_mint,
        &ctx.accounts.token_program,
    )
}

fn update_pdas(
    ctx: &mut Context<BuyCompetitionTicket>,
    competition_index: u32,
    tickets_indexes: &[u32],
    now: UnixTimestamp,
) -> Result<()> {
    for &ticket_index in tickets_indexes {
        let ticket = CompetitionTicket {
            buyer: ctx.accounts.user.key(),
            timestamp: now,
            ticket_index,
        };
        ctx.accounts.competition_tickets.tickets.push(ticket);
    }

    let competitions = &mut ctx.accounts.competitions_config;
    competitions.competitions[competition_index as usize].sold_tickets += tickets_indexes.len() as u32;

    Ok(())
}
