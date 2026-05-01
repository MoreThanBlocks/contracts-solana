use crate::model::get_vector_space;
use anchor_lang::prelude::*;

#[account]
pub struct BoxesInstantDraws {
    /// Needed just for backend to watch this PDA.
    pub claimed_draws_count: u32,
    /// In case we want to add more fields to this PDA in future.
    _reserved: [u8; 320],
    /// All draws for all boxes. Append-only list.
    pub draws: Vec<BoxesInstantDraw>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct BoxesInstantDraw {
    pub force: [u8; 32],
}

impl BoxesInstantDraws {
    pub fn space(num_draws: usize) -> usize {
        0
            + 8   // account discriminator
            + 4   // claimed_draws_count: u32
            + 320 // _reserved: [u8; 320]
            // draws: Vec<BoxesInstantDraw>
            + get_vector_space(num_draws, BoxesInstantDraw::INIT_SPACE)
    }
}

impl BoxesInstantDraw {
    pub fn new(force: [u8; 32]) -> Self {
        Self { force }
    }
}
