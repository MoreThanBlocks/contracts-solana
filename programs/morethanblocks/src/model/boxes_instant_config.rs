use crate::error::Error;
use crate::model::get_vector_space;
use anchor_lang::prelude::*;
use anchor_spl::token::Mint;
use crate::util::TOKEN_USDC;

#[account]
pub struct BoxesInstantConfig {
    /// Who can update boxes list.
    pub authority: Pubkey,
    /// Our backend public key.
    pub backend_pubkey: [u8; 32],
    /// In case we want to add more fields to this PDA in future.
    _reserved: [u8; 320],
    /// All boxes. Append-only list.
    pub boxes: Vec<BoxInstantConfig>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace)]
pub struct BoxInstantConfig {
    /// Obsolete. Should not be used.
    /// We always use USDC token.
    pub token: Pubkey,

    /// Whether this box is currently available for purchase.
    pub is_active: bool,

    /// Price of the box.
    /// In smallest unit of the SPL token.
    pub price: u64,

    /// Amount of the reward.
    pub reward_amount: u64,

    /// Chance to win.
    /// We will generate random u64 number (x).
    /// Win if `x < reward_probability`.
    pub reward_probability: u64,

    /// Unix timestamp, seconds.
    pub created_at: i64,
}

impl BoxesInstantConfig {
    pub fn space(num_boxes: usize) -> usize {
        0
            + 8   // account discriminator
            + 32  // authority: Pubkey
            + 32  // backend_pubkey: [u8; 32]
            + 320 // _reserved: [u8; 320]
            // boxes: Vec<BoxInstantConfig>
            + get_vector_space(num_boxes, BoxInstantConfig::INIT_SPACE)
    }

    pub fn get_box(
        &self,
        index: u32,
        token_mint: &Account<Mint>,
    ) -> Result<&BoxInstantConfig> {
        let index = index as usize;
        require!(
            index < self.boxes.len(),
            Error::BoxesInstantConfig_BoxIndexOutOfBounds,
        );
        let box_config = &self.boxes[index];
        require_eq!(
            &TOKEN_USDC,
            &token_mint.key(),
            Error::BoxesInstantConfig_WrongToken,
        );
        Ok(box_config)
    }
}
