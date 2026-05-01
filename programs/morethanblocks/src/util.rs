use crate::error::Error;
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};
use anchor_spl::{associated_token, token};
use orao_solana_vrf::state::RandomnessAccountData;

mod ed25519;
mod usdc;

pub use ed25519::*;
pub use usdc::*;

// New lines kept here to match deployed program.
// (Affects line numbers in panic!)



















pub fn spl_transfer<'a>(
    from: &Account<'a, TokenAccount>,
    from_authority: AccountInfo<'a>,
    to: &Account<'a, TokenAccount>,
    amount: u64,
    signer_seeds: &[&[&[u8]]],
    token_mint: &Account<'a, Mint>,
    token_program: &Program<'a, Token>,
) -> Result<()> {
    let decimals = token_mint.decimals;
    let cpi_accounts = token::TransferChecked {
        mint: token_mint.to_account_info(),
        from: from.to_account_info(),
        to: to.to_account_info(),
        authority: from_authority,
    };
    let cpi_program = token_program.to_account_info();
    let cpi_context = CpiContext::new(cpi_program, cpi_accounts).with_signer(signer_seeds);
    token::transfer_checked(cpi_context, amount, decimals)
}

/// Creates an associated token account (ATA) for the given user if it does not already exist.
///
/// - `payer` — account paying for the creation
/// - `user` — owner of the new ATA
/// - `ata` — AccountInfo with address `get_associated_token_address(user, mint))`
pub fn create_ata_if_missing<'info>(
    payer: &Signer<'info>,
    user: &AccountInfo<'info>,
    ata: &AccountInfo<'info>,
    mint: &Account<'info, Mint>,
    token_program: &Program<'info, Token>,
    associated_token_program: &Program<'info, AssociatedToken>,
    system_program: &Program<'info, System>,
) -> Result<()> {
    if !ata.data_is_empty() {
        return Ok(());
    }

    let cpi_accounts = associated_token::Create {
        payer: payer.to_account_info(),
        associated_token: ata.clone(),
        authority: user.clone(),
        mint: mint.to_account_info(),
        system_program: system_program.to_account_info(),
        token_program: token_program.to_account_info(),
    };

    let cpi_ctx = CpiContext::new(associated_token_program.to_account_info(), cpi_accounts);
    associated_token::create(cpi_ctx)?;

    Ok(())
}

pub fn get_randomness(account: &AccountInfo) -> Result<RandomnessAccountData> {
    if account.data_is_empty() {
        return Err(ProgramError::UninitializedAccount.into());
    }
    let buf = &mut &account.data.borrow()[..];
    RandomnessAccountData::try_deserialize(buf)
}

pub fn get_random_u64(account: &AccountInfo) -> Result<u64> {
    let randomness = get_randomness(account)?;
    let random_64_bytes = randomness
        .fulfilled_randomness()
        .ok_or(Error::VRF_RandomNotReady)?;

    let random_8_bytes: [u8; 8] = random_64_bytes[..8]
        .try_into()
        .unwrap();
    Ok(u64::from_le_bytes(random_8_bytes))
}

pub fn u32_as_seed(value: u32) -> [u8; 4] {
    value.to_le_bytes()
}
