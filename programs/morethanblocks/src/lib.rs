#![allow(deprecated)]
#![allow(unexpected_cfgs)]
#![allow(clippy::identity_op)]

use crate::instructions::*;
use crate::model::*;
use anchor_lang::prelude::*;

mod instructions;
mod model;
mod util;
mod error;

// New lines kept here to match deployed program.
// (Affects line numbers in panic!)


declare_id!("4kCE2755q2W1XbGahQrw4ZS2guHBnajFq7UdJc7sjTdW");





#[cfg(not(feature = "no-entrypoint"))]
solana_security_txt::security_txt! {
    name: "MoreThanBlocks",
    project_url: "https://morethanblocks.com",
    contacts: "email:hello@morethanblocks.com,link:https://morethanblocks.com/security",
    policy: "https://morethanblocks.com/security",
    preferred_languages: "en",
    source_code: "https://github.com/morethanblocks/contracts-solana"
}

#[program]
pub mod morethanblocks {
    use super::*;

    ////// Instant boxes

    pub fn admin_add_box_instant(
        ctx: Context<AdminAddBoxInstant>,
        new_box: BoxInstantConfig,
    ) -> Result<()> {
        admin_add_box_instant_impl(ctx, new_box)
    }

    pub fn admin_update_boxes_instant(
        ctx: Context<AdminUpdateBoxesInstant>,
        boxes_to_update: Vec<u32>,
    ) -> Result<()> {
        admin_update_boxes_instant_impl(ctx, boxes_to_update)
    }

    pub fn buy_box_instant(
        ctx: Context<BuyBoxInstant>,
        force: [u8; 32],
    ) -> Result<()> {
        buy_box_instant_impl(ctx, force)
    }

    pub fn claim_reward_box_instant(
        ctx: Context<ClaimRewardBoxInstant>,
        force: [u8; 32],
    ) -> Result<()> {
        claim_reward_box_instant_impl(ctx, force)
    }

    ////// Timed boxes (Competitions)

    pub fn admin_add_competition(
        ctx: Context<AdminAddCompetition>,
        new_competition: CompetitionConfig,
    ) -> Result<()> {
        admin_add_competition_impl(ctx, new_competition)
    }

    pub fn buy_competition_ticket(
        ctx: Context<BuyCompetitionTicket>,
        competition_index: u32,
        tickets_count: u8,
    ) -> Result<()> {
        buy_competition_ticket_impl(ctx, competition_index, tickets_count)
    }

    pub fn admin_finalize_competition(
        ctx: Context<AdminFinalizeCompetition>,
        competition_index: u32,
        force: [u8; 32],
    ) -> Result<()> {
        admin_finalize_competition_impl(ctx, competition_index, force)
    }

    pub fn admin_refund_competition(
        ctx: Context<AdminRefundCompetition>,
        competition_index: u32,
    ) -> Result<()> {
        admin_refund_competition_impl(ctx, competition_index)
    }

    pub fn admin_refund_competition_batched<'info>(
        ctx: Context<'_, '_, 'info, 'info, AdminRefundCompetitionBatched<'info>>,
        competition_index: u32,
        expected_refund_count: u32,
    ) -> Result<()> {
        admin_refund_competition_batched_impl(ctx, competition_index, expected_refund_count)
    }

    ////// Admin

    pub fn admin_initialize_all(
        ctx: Context<AdminInitializeAll>,
        authority: Pubkey,
        backend_pubkey: [u8; 32],
    ) -> Result<()> {
        admin_initialize_all_impl(ctx, authority, backend_pubkey)
    }

    pub fn admin_set_config_manager(
        ctx: Context<AdminSetConfigManager>,
        new_config_manager: Pubkey,
    ) -> Result<()> {
        admin_set_config_manager_impl(ctx, new_config_manager)
    }

    pub fn admin_set_backend_pubkey(
        ctx: Context<AdminSetBackendPubkey>,
        new_backend_pubkey: [u8; 32],
    ) -> Result<()> {
        admin_set_backend_pubkey_impl(ctx, new_backend_pubkey)
    }

    pub fn admin_set_owner(
        ctx: Context<AdminSetOwner>,
        new_owner: Pubkey,
    ) -> Result<()> {
        admin_set_owner_impl(ctx, new_owner)
    }

    pub fn admin_withdraw(
        ctx: Context<AdminWithdraw>,
        blocked_amount: u64,
    ) -> Result<()> {
        admin_withdraw_impl(ctx, blocked_amount)
    }
}
