use crate::error::Error;
use crate::model::{BoxInstantConfig, BoxesInstantConfig};
use crate::util::TOKEN_USDC;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct AdminAddBoxInstant<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,

        owner = crate::id(),
        seeds = [b"boxes/instant/config"],
        bump,

        has_one = authority,

        realloc = BoxesInstantConfig::space(boxes_instant_config.boxes.len() + 1),
        realloc::payer = authority,
        realloc::zero = false,
    )]
    pub boxes_instant_config: Account<'info, BoxesInstantConfig>,

    pub system_program: Program<'info, System>,
}

pub fn admin_add_box_instant_impl(
    ctx: Context<AdminAddBoxInstant>,
    mut new_box: BoxInstantConfig,
) -> Result<()> {
    let boxes_config = &mut ctx.accounts.boxes_instant_config;

    require_keys_eq!(
        new_box.token,
        TOKEN_USDC,
        Error::Token_NotUSDC,
    );
    require!(
        0 < new_box.price && new_box.price <= new_box.reward_amount
        && new_box.reward_probability > 0,
        Error::AdminAddBoxInstant_InvalidBoxConfig,
    );

    let now = Clock::get()?.unix_timestamp;
    new_box.created_at = now;

    boxes_config.boxes.push(new_box);

    Ok(())
}
