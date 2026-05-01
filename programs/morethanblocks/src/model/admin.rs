use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct AdminVault {
    /// Who can withdraw funds.
    pub authority: Pubkey,
}


impl AdminVault {
    pub const SPACE: usize = 8  // account discriminator
        + Self::INIT_SPACE;
}
