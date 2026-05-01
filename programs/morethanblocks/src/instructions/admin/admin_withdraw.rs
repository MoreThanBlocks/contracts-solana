use crate::model::AdminVault;
use crate::util;
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};

#[derive(Accounts)]
pub struct AdminWithdraw<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    /// Check that `authority` is allowed to withdraw.
    #[account(
        owner = crate::id(),
        seeds = [b"vault"],
        bump,

        has_one = authority,
    )]
    pub program_vault: Account<'info, AdminVault>,

    #[account(
        init_if_needed,
        payer = authority,
        associated_token::mint = token_mint,
        associated_token::authority = authority,
        associated_token::token_program = token_program,
    )]
    pub token_user_account: Account<'info, TokenAccount>,
    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = program_vault,
        associated_token::token_program = token_program,
    )]
    pub token_program_account: Account<'info, TokenAccount>,
    pub token_mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,

    pub system_program: Program<'info, System>,
}

pub fn admin_withdraw_impl(
    ctx: Context<AdminWithdraw>,
    blocked_amount: u64,
) -> Result<()> {
    let program_amount = ctx.accounts.token_program_account.amount;
    let withdraw_amount = program_amount.saturating_sub(blocked_amount);

    if withdraw_amount == 0 {
        msg!("No amount to withdraw.");
        return Err(ProgramError::InsufficientFunds.into());
    }

    let bump = ctx.bumps.program_vault;
    let signer_seeds: &[&[&[u8]]] = &[&[b"vault", &[bump]]];

    util::spl_transfer(
        &ctx.accounts.token_program_account,
        ctx.accounts.program_vault.to_account_info(),
        &ctx.accounts.token_user_account,
        withdraw_amount,
        signer_seeds,
        &ctx.accounts.token_mint,
        &ctx.accounts.token_program,
    )
}
