use crate::model::AdminVault;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct AdminSetOwner<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,

        owner = crate::id(),
        seeds = [b"vault"],
        bump,

        has_one = authority,
    )]
    pub program_vault: Account<'info, AdminVault>,

    pub system_program: Program<'info, System>,
}

pub fn admin_set_owner_impl(
    ctx: Context<AdminSetOwner>,
    new_owner: Pubkey,
) -> Result<()> {
    if new_owner == Pubkey::default() {
        return Err(ProgramError::InvalidArgument.into());
    }
    ctx.accounts.program_vault.authority = new_owner;

    Ok(())
}
