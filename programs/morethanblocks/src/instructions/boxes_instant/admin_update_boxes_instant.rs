use crate::model::BoxesInstantConfig;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct AdminUpdateBoxesInstant<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,

        owner = crate::id(),
        seeds = [b"boxes/instant/config"],
        bump,

        has_one = authority,
    )]
    pub boxes_instant_config: Account<'info, BoxesInstantConfig>,

    pub system_program: Program<'info, System>,
}

pub fn admin_update_boxes_instant_impl(
    ctx: Context<AdminUpdateBoxesInstant>,
    boxes_to_update: Vec<u32>,
) -> Result<()> {
    let boxes_config = &mut ctx.accounts.boxes_instant_config;

    for x in boxes_to_update {
        let i = x / 2;
        let is_active = x % 2 == 1;
        boxes_config.boxes[i as usize].is_active = is_active;
    }

    Ok(())
}
