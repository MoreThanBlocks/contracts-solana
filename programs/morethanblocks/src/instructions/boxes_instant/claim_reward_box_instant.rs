use crate::error::Error;
use crate::model::{BoxInstantDraw, BoxesInstantConfig, BoxesInstantDraws};
use crate::util;
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};
use orao_solana_vrf::RANDOMNESS_ACCOUNT_SEED;
use std::ops::DerefMut;

#[derive(Accounts)]
#[instruction(force: [u8; 32])]
pub struct ClaimRewardBoxInstant<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,

        owner = crate::id(),
        seeds = [b"boxes/instant/draws/".as_ref(), &force],
        bump,

        // Only original user can claim reward.
        has_one = user,
    )]
    pub box_instant_draw: Account<'info, BoxInstantDraw>,

    /// CHECK:
    #[account(
        seeds = [RANDOMNESS_ACCOUNT_SEED, &force],
        seeds::program = orao_solana_vrf::ID,
        bump,
    )]
    pub orao_random: AccountInfo<'info>,

    #[account(
        init_if_needed,
        payer = user,
        associated_token::mint = token_mint,
        associated_token::authority = user,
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
    /// CHECK:
    /// Owner of `token_program_account` (ATA)
    #[account(seeds = [b"vault"], bump)]
    pub program_vault: UncheckedAccount<'info>,
    pub token_mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,

    #[account(
        owner = crate::id(),
        seeds = [b"boxes/instant/config"],
        bump,
    )]
    pub boxes_instant_config: Account<'info, BoxesInstantConfig>,
    #[account(
        mut,

        owner = crate::id(),
        seeds = [b"boxes/instant/draws"],
        bump,
    )]
    pub boxes_instant_draws: Account<'info, BoxesInstantDraws>,

    pub system_program: Program<'info, System>,
}

pub fn claim_reward_box_instant_impl(
    mut ctx: Context<ClaimRewardBoxInstant>,
    _force: [u8; 32],
) -> Result<()> {
    let reward_amount = get_reward_amount(&mut ctx)?;
    update_pda_data(&mut ctx);
    transfer_reward_to_user(ctx, reward_amount)?;
    Ok(())
}

fn update_pda_data(ctx: &mut Context<ClaimRewardBoxInstant>) {
    ctx.accounts.boxes_instant_draws.claimed_draws_count += 1;
}

fn get_reward_amount(ctx: &mut Context<ClaimRewardBoxInstant>) -> Result<u64> {
    let random_account = &ctx.accounts.orao_random;
    let random_value = util::get_random_u64(random_account)?;

    let draw_pda = ctx.accounts.box_instant_draw.deref_mut();
    require!(!draw_pda.is_claimed, Error::ClaimRewardBoxInstant_AlreadyClaimed);
    draw_pda.is_claimed = true;

    let box_index = draw_pda.box_index;
    let box_config = ctx
        .accounts
        .boxes_instant_config
        .get_box(box_index, &ctx.accounts.token_mint)?;

    let is_winner = random_value < box_config.reward_probability;
    require!(is_winner, Error::ClaimRewardBoxInstant_NotWinner);

    Ok(box_config.reward_amount)
}

fn transfer_reward_to_user(
    ctx: Context<ClaimRewardBoxInstant>,
    reward_amount: u64,
) -> Result<()> {
    require_gte!(
        ctx.accounts.token_program_account.amount,
        reward_amount,
        Error::ClaimRewardBoxInstant_VaultInsufficientFunds,
    );

    let bump = ctx.bumps.program_vault;
    let signer_seeds: &[&[&[u8]]] = &[&[b"vault", &[bump]]];

    util::spl_transfer(
        &ctx.accounts.token_program_account,
        ctx.accounts.program_vault.to_account_info(),
        &ctx.accounts.token_user_account,
        reward_amount,
        signer_seeds,
        &ctx.accounts.token_mint,
        &ctx.accounts.token_program,
    )
}
