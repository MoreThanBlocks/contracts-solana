use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct BoxInstantDraw {
    pub user: Pubkey,
    pub box_index: u32,
    pub draw_time: i64,
    pub is_claimed: bool,
}

impl BoxInstantDraw {
    pub const SPACE: usize = 8  // account discriminator
        + Self::INIT_SPACE;

    pub fn new(user: Pubkey, box_index: u32, draw_time: i64) -> Self {
        Self { user, box_index, draw_time, is_claimed: false }
    }

    pub fn set_claimed(&mut self) {
        self.is_claimed = true;
    }
}
