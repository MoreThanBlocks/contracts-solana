use anchor_lang::error_code;

#[allow(non_camel_case_types)]
#[error_code]
pub enum Error {
    /////////////////////////////////// Boxes

    // model/boxes_instant_config
    #[msg("Box index is out of bounds.")]
    BoxesInstantConfig_BoxIndexOutOfBounds,
    #[msg("Provided token mint must be USDC.")]
    BoxesInstantConfig_WrongToken,

    // admin_add_box_instant
    #[msg("Invalid new box config")]
    AdminAddBoxInstant_InvalidBoxConfig,

    // buy_box_instant
    #[msg("Request expired")]
    BuyBoxInstant_RequestExpired,
    #[msg("Data in buy request is not valid.")]
    BuyBoxInstant_InvalidRequest,
    #[msg("Box is not active. It can't be bought.")]
    BuyBoxInstant_BoxIsNotActive,

    // claim_reward_box_instant
    #[msg("You did not win.")]
    ClaimRewardBoxInstant_NotWinner,
    #[msg("You already claimed the reward.")]
    ClaimRewardBoxInstant_AlreadyClaimed,
    #[msg("The program's vault does not have enough tokens to pay the reward. Please try claiming again later.")]
    ClaimRewardBoxInstant_VaultInsufficientFunds,

    /////////////////////////////////// Competitions

    // model/competitions
    #[msg("Competition index is out of bounds.")]
    Competitions_CompetitionIndexOutOfBounds,
    #[msg("Provided token mint must be USDC.")]
    Competitions_WrongToken,

    // admin_add_competition
    #[msg("Total tickets must be > 0")]
    AdminAddCompetition_InvalidTotalTickets,
    #[msg("Competition end time must be in the future")]
    AdminAddCompetition_InvalidEndsAt,
    #[msg("Winners must be > 0 and <= total tickets")]
    AdminAddCompetition_InvalidWinnersCount,

    // buy_competition_ticket
    #[msg("Request expired")]
    BuyCompetitionTicket_RequestExpired,
    #[msg("Data in buy request is not valid.")]
    BuyCompetitionTicket_InvalidRequest,
    #[msg("Competition already ended")]
    BuyCompetitionTicket_CompetitionEnded,
    #[msg("Competition already finalized")]
    BuyCompetitionTicket_CompetitionFinalized,
    #[msg("Ticket index already sold")]
    BuyCompetitionTicket_TicketAlreadySold,
    #[msg("Invalid count of tickets to buy")]
    BuyCompetitionTicket_InvalidBuyTicketCount,

    // admin_finalize_competition
    #[msg("Can't finalize — time is not over yet.")]
    AdminFinalizeCompetition_TooEarlyToFinalize,
    #[msg("Competition already finalized.")]
    AdminFinalizeCompetition_AlreadyFinalized,

    // admin_refund_competition
    #[msg("Only tickets-based competitions can be refunded.")]
    AdminRefundCompetition_NotTicketsBased,
    #[msg("Can't refund — competition already finalized.")]
    AdminRefundCompetition_AlreadyFinalized,
    #[msg("Provided param refund_count is not valid.")]
    AdminRefundCompetition_InvalidRefundCount,
    #[msg("Provided buyer account doesn't match actual buyer account.")]
    AdminRefundCompetition_InvalidBuyer,

    /////////////////////////////////// Other

    // token usdc
    #[msg("Token must be USDC.")]
    Token_NotUSDC,

    // ed25519
    #[msg("Signature verification failed.")]
    ED25519_SigVerificationFailed,

    // vrf
    #[msg("Random value is not ready yet.")]
    VRF_RandomNotReady,
}
