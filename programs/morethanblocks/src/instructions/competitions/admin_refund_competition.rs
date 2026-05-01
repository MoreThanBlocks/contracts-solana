use crate::error::Error;
use crate::model::{CompetitionStatus, CompetitionStatusRefunded, CompetitionTickets, CompetitionType, CompetitionsConfig};
use crate::util;
use crate::util::{u32_as_seed, TOKEN_USDC};
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};

#[derive(Accounts)]
#[instruction(competition_index: u32)]
pub struct AdminRefundCompetition<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,

        owner = crate::id(),
        seeds = [b"boxes/timed/config"],
        bump,

        has_one = authority,
    )]
    pub competitions_config: Account<'info, CompetitionsConfig>,

    #[account(
        owner = crate::id(),
        seeds = [
            b"boxes/timed/".as_ref(),
            &u32_as_seed(competition_index),
            b"/tickets",
        ],
        bump,
    )]
    pub competition_tickets: Account<'info, CompetitionTickets>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = program_vault,
        associated_token::token_program = token_program,
    )]
    pub token_program_account: Account<'info, TokenAccount>,
    /// CHECK: Should not exist.
    /// Owner of `token_program_account` (ATA)
    #[account(seeds = [b"vault"], bump)]
    pub program_vault: UncheckedAccount<'info>,
    pub token_mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,

    pub system_program: Program<'info, System>,
}

pub fn admin_refund_competition_impl<'info>(
    ctx: Context<'_, '_, 'info, 'info, AdminRefundCompetition<'info>>,
    competition_index: u32,
    expected_refund_count: u32,
) -> Result<()> {
    let competitions = &mut ctx.accounts.competitions_config;
    let competition = &mut competitions.competitions[competition_index as usize];

    require!(
        matches!(competition.type_, CompetitionType::TicketsBased(_)),
        Error::AdminRefundCompetition_NotTicketsBased,
    );
    require_eq!(
        &TOKEN_USDC,
        &ctx.accounts.token_mint.key(),
        Error::Competitions_WrongToken,
    );

    let mut refund_count = match &competition.status {
        CompetitionStatus::Active => 0,
        CompetitionStatus::Refunded(s) => s.refund_count,
        CompetitionStatus::Finalized(_) => {
            return Err(error!(Error::AdminRefundCompetition_AlreadyFinalized));
        }
    };
    require_eq!(expected_refund_count, refund_count, Error::AdminRefundCompetition_InvalidRefundCount);

    let refund_amount = competition.price;

    if refund_amount == 0 {
        require!(matches!(&competition.status, CompetitionStatus::Active), Error::AdminRefundCompetition_InvalidRefundCount);
        // No need to refund if ticket price is zero.
        competition.status = CompetitionStatus::Refunded(CompetitionStatusRefunded {
            refund_count: competition.sold_tickets,
        });
        return Ok(());
    }

    // Iterate through remaining_accounts (batch of user token accounts - ATAs)
    for chunk in ctx.remaining_accounts.chunks(2) {
        let buyer_actual = &chunk[0];
        let buyer_ata_actual = &chunk[1];

        // Get expected buyer from PDA
        let buyer_expected = ctx.accounts.competition_tickets.tickets[refund_count as usize].buyer;

        // Derive expected ATA address for this buyer
        let buyer_ata_expected = anchor_spl::associated_token::get_associated_token_address(
            &buyer_expected,
            &ctx.accounts.token_mint.key(),
        );

        // Verify the passed account is the correct ATA
        require_keys_eq!(buyer_expected, buyer_actual.key(), Error::AdminRefundCompetition_InvalidBuyer);
        require_keys_eq!(buyer_ata_expected, buyer_ata_actual.key(), Error::AdminRefundCompetition_InvalidBuyer);

        util::create_ata_if_missing(
            &ctx.accounts.authority,
            buyer_actual,
            buyer_ata_actual,
            &ctx.accounts.token_mint,
            &ctx.accounts.token_program,
            &ctx.accounts.associated_token_program,
            &ctx.accounts.system_program,
        )?;

        // Deserialize into Account<TokenAccount>
        let token_user_account = Account::<TokenAccount>::try_from(buyer_ata_actual)?;

        let bump = ctx.bumps.program_vault;
        let signer_seeds: &[&[&[u8]]] = &[&[b"vault", &[bump]]];

        util::spl_transfer(
            &ctx.accounts.token_program_account,
            ctx.accounts.program_vault.to_account_info(),
            &token_user_account,
            refund_amount,
            signer_seeds,
            &ctx.accounts.token_mint,
            &ctx.accounts.token_program,
        )?;

        refund_count += 1;
    }

    competition.status = CompetitionStatus::Refunded(CompetitionStatusRefunded { refund_count });

    Ok(())
}
