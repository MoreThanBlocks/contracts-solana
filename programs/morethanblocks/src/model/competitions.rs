use crate::error::Error;
use crate::model::get_vector_space;
use anchor_lang::prelude::*;
use anchor_spl::token::Mint;
use crate::util::TOKEN_USDC;

// This constraint is for simplicity.
// Orao VRF provides us 64 random u8 numbers,
// that is 16 random u32 number.
// We will use these numbers as winners indexes.
pub const COMPETITIONS_MAX_WINNERS: u32 = 16;

#[account]
pub struct CompetitionsConfig {
    /// Who can manage competitions (add new and finalize results).
    pub authority: Pubkey,
    /// Our backend public key.
    pub backend_pubkey: [u8; 32],
    /// In case we want to add more fields to this PDA in future.
    _reserved: [u8; 320],
    /// All competitions. Append-only list.
    pub competitions: Vec<CompetitionConfig>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct CompetitionTypeTimeBased {
    /// Competition end time (Unix timestamp, seconds).
    pub ends_at: i64,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct CompetitionTypeTicketsBased {
    /// Total number of tickets available for sale (some may remain unsold).
    pub total_tickets: u32,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub enum CompetitionType {
    /// Limited time, unlimited tickets, dynamic reward.
    TimeBased(CompetitionTypeTimeBased),
    /// Unlimited time, limited tickets, fixed reward.
    TicketsBased(CompetitionTypeTicketsBased),
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct CompetitionConfig {
    /// Obsolete. Should not be used.
    /// We always use USDC token.
    pub token: Pubkey,

    pub type_: CompetitionType,

    /// Unix timestamp, seconds.
    pub created_at: i64,

    /// Number of winners in this competition.
    pub winners_count: u32,

    /// Price of the ticket.
    /// In smallest unit of the SPL token
    pub price: u64,

    /// Maximum amount of tickets which can be bought in single transaction.
    /// Zero means unlimited.
    pub max_buy_tickets_per_tx: u8,

    /// Maximum total amount of tickets which can be bought by single wallet.
    /// Enforced on backend (no checks in smart contract).
    /// Zero means unlimited.
    pub max_buy_tickets_per_wallet: u16,

    // next fields can be changed

    /// Number of tickets that have already been sold.
    pub sold_tickets: u32,

    pub status: CompetitionStatus,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub enum CompetitionStatus {
    Active,
    /// Competition is finalized if winners were selected.
    /// Competitions can be ended as per `r#type`, but not yet finalized.
    /// Also potentially can be not ended yet, but already finalized.
    /// In both cases users can't buy tickets.
    Finalized(CompetitionStatusFinalized),
    Refunded(CompetitionStatusRefunded),
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct CompetitionStatusFinalized {
    /// Results of the competition.
    /// Force for Orao VRF.
    /// Orao will give us 64 random u8 numbers,
    /// that is 16 random u32 number.
    /// We will take first N numbers and it will be indexes of winners.
    pub results_force: [u8; 32],
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct CompetitionStatusRefunded {
    /// How many tickets were already refunded.
    /// Tickets are fully refunded when equal to `sold_tickets`
    pub refund_count: u32,
}

#[account]
pub struct CompetitionTickets {
    /// In case we want to add more fields to this PDA in future.
    _reserved: [u8; 320],
    /// All purchased tickets on Solana chain. Append-only list.
    pub tickets: Vec<CompetitionTicket>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct CompetitionTicket {
    /// Who bought the ticket.
    pub buyer: Pubkey,
    /// When ticket was bought.
    pub timestamp: i64,

    /// Ticket index (unique across all chains).
    pub ticket_index: u32,
}

impl CompetitionsConfig {
    pub fn space(num_competitions: usize) -> usize {
        0
            + 8   // account discriminator
            + 32  // authority: Pubkey
            + 32  // backend_pubkey: [u8; 32]
            + 320 // _reserved: [u8; 320]
            // competitions: Vec<CompetitionConfig>
            + get_vector_space(num_competitions, CompetitionConfig::INIT_SPACE)
    }

    pub fn get_competition(
        &self,
        index: u32,
        token_mint: &Account<Mint>,
    ) -> Result<&CompetitionConfig> {
        let index = index as usize;
        require!(
            index < self.competitions.len(), Error::Competitions_CompetitionIndexOutOfBounds,
        );
        let config = &self.competitions[index];
        require_eq!(
            &TOKEN_USDC,
            &token_mint.key(),
            Error::Competitions_WrongToken,
        );
        Ok(config)
    }
}

impl CompetitionTickets {
    pub fn space(num_tickets: usize) -> usize {
        0
            + 8   // account discriminator
            + 320 // _reserved: [u8; 320]
            // tickets: Vec<CompetitionTicket>
            + get_vector_space(num_tickets, CompetitionTicket::INIT_SPACE)
    }
}
