use crate::error::Error;
use crate::instructions::BUY_BOX_INSTANT_OPCODE;
use crate::model::{BoxInstantConfig, BoxInstantDraw, BoxesInstantConfig, BoxesInstantDraw, BoxesInstantDraws};
use crate::util;
use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::UnixTimestamp;
use anchor_lang::solana_program::instruction::Instruction;
use anchor_lang::solana_program::sysvar::instructions::{load_current_index_checked, load_instruction_at_checked};
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};
use orao_solana_vrf::cpi::accounts::RequestV2;
use orao_solana_vrf::program::OraoVrf;
use orao_solana_vrf::state::NetworkState;
use orao_solana_vrf::CONFIG_ACCOUNT_SEED;
use orao_solana_vrf::RANDOMNESS_ACCOUNT_SEED;

#[derive(Accounts)]
#[instruction(force: [u8; 32])]
pub struct BuyBoxInstant<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init,

        owner = crate::id(),
        seeds = [b"boxes/instant/draws/".as_ref(), &force],
        bump,

        payer = user,
        space = BoxInstantDraw::SPACE,
    )]
    pub box_instant_draw: Account<'info, BoxInstantDraw>,

    /// CHECK:
    #[account(
        mut,
        seeds = [RANDOMNESS_ACCOUNT_SEED, &force],
        seeds::program = orao_solana_vrf::ID,
        bump,
    )]
    pub orao_random: AccountInfo<'info>,

    #[account(
        mut,
        associated_token::mint = token_mint,
        associated_token::authority = user,
        associated_token::token_program = token_program,
    )]
    pub token_user_account: Account<'info, TokenAccount>,
    #[account(
        init_if_needed,
        payer = user,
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
    pub boxes_instant_config: Box<Account<'info, BoxesInstantConfig>>,

    #[account(
        mut,

        owner = crate::id(),
        seeds = [b"boxes/instant/draws"],
        bump,

        realloc = BoxesInstantDraws::space(
            boxes_instant_draws.draws.len() + 1
        ),
        realloc::payer = user,
        realloc::zero = false,
    )]
    pub boxes_instant_draws: Box<Account<'info, BoxesInstantDraws>>,

    /// CHECK:
    #[account(mut)]
    pub orao_treasury: AccountInfo<'info>,
    #[account(
        mut,
        seeds = [CONFIG_ACCOUNT_SEED],
        seeds::program = orao_solana_vrf::ID,
        bump,
    )]
    pub orao_config: Account<'info, NetworkState>,
    pub orao_vrf: Program<'info, OraoVrf>,

    /// CHECK:
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    pub ix_sysvar: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct BuyBoxInstantRequest {
    pub opcode: u32,
    pub user: Pubkey,
    pub box_index: u32,
    /// Only used to prevent replay attacks.
    pub force: [u8; 32],
    /// Until what time this purchase request is valid (Unix timestamp, seconds)
    pub valid_until: i64,
}

pub fn buy_box_instant_impl(
    mut ctx: Context<BuyBoxInstant>,
    force: [u8; 32],
) -> Result<()> {
    let now = Clock::get()?.unix_timestamp;

    let (box_index, box_) = enforce_website_only_purchase(&ctx, force, now)?;

    pay_for_box(&ctx, box_)?;
    update_pda_data(&mut ctx, box_index, force, now)?;
    request_random_number(ctx, force)?;
    Ok(())
}

fn enforce_website_only_purchase<'a>(
    ctx: &'a Context<BuyBoxInstant>,
    force: [u8; 32],
    now: UnixTimestamp,
) -> Result<(u32, &'a BoxInstantConfig)> {
    let buy_request = verify_backend_signature(ctx)?;

    let boxes = &ctx.accounts.boxes_instant_config;
    let box_ = boxes.get_box(buy_request.box_index, &ctx.accounts.token_mint)?;

    validate_buy_request(ctx, &buy_request, force, box_, now)?;
    Ok((buy_request.box_index, box_))
}

fn verify_backend_signature(ctx: &Context<BuyBoxInstant>) -> Result<BuyBoxInstantRequest> {
    // Determine Ed25519Program instruction index
    let current_index = load_current_index_checked(&ctx.accounts.ix_sysvar)?;
    require_neq!(current_index, 0);
    let previous_index = (current_index - 1) as usize;

    // Get what should be the Ed25519Program instruction
    let ix: Instruction = load_instruction_at_checked(previous_index, &ctx.accounts.ix_sysvar)?;

    let backend_pubkey = &ctx.accounts.boxes_instant_config.backend_pubkey;

    // Check that ix is what we expect to have been sent
    util::read_backend_request_from_ed25519_ix(&ix, backend_pubkey)
}

fn validate_buy_request(
    ctx: &Context<BuyBoxInstant>,
    request: &BuyBoxInstantRequest,
    force: [u8; 32],
    box_: &BoxInstantConfig,
    now: UnixTimestamp,
) -> Result<()> {
    require_eq!(request.opcode, BUY_BOX_INSTANT_OPCODE, Error::BuyBoxInstant_InvalidRequest);

    require_keys_eq!(request.user, ctx.accounts.user.key(), Error::BuyBoxInstant_InvalidRequest);

    require!(request.force == force, Error::BuyBoxInstant_InvalidRequest);

    require!(now <= request.valid_until, Error::BuyBoxInstant_RequestExpired);

    require!(box_.is_active, Error::BuyBoxInstant_BoxIsNotActive);

    Ok(())
}

fn pay_for_box(ctx: &Context<BuyBoxInstant>, box_: &BoxInstantConfig) -> Result<()> {
    let box_cost = box_.price;

    util::spl_transfer(
        &ctx.accounts.token_user_account,
        ctx.accounts.user.to_account_info(),
        &ctx.accounts.token_program_account,
        box_cost,
        &[],
        &ctx.accounts.token_mint,
        &ctx.accounts.token_program,
    )
}

fn update_pda_data(
    ctx: &mut Context<BuyBoxInstant>,
    box_index: u32,
    force: [u8; 32],
    now: UnixTimestamp,
) -> Result<()> {
    {
        let draw = BoxInstantDraw::new(ctx.accounts.user.key(), box_index, now);
        ctx.accounts.box_instant_draw.set_inner(draw);
    }

    {
        let draw = BoxesInstantDraw::new(force);
        ctx.accounts.boxes_instant_draws.draws.push(draw);
    }

    Ok(())
}

fn request_random_number(
    ctx: Context<BuyBoxInstant>,
    force: [u8; 32],
) -> Result<()> {
    let cpi_program = ctx.accounts.orao_vrf.to_account_info();
    let cpi_accounts = RequestV2 {
        payer: ctx.accounts.user.to_account_info(),
        network_state: ctx.accounts.orao_config.to_account_info(),
        treasury: ctx.accounts.orao_treasury.to_account_info(),
        request: ctx.accounts.orao_random.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
    orao_solana_vrf::cpi::request_v2(cpi_ctx, force)
}
