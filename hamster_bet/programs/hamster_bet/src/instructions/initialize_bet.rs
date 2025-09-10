use anchor_lang::prelude::*;
use crate::{
    constants::ADMIN_WALLET,
    errors::HamsterBetError,
    states::BetState,
};

#[derive(Accounts)]
pub struct InitializeBet<'info> {
    #[account(
        mut,
        constraint = user.key() == ADMIN_WALLET.parse::<Pubkey>().unwrap() @ HamsterBetError::InvalidAdmin
    )]
    pub user: Signer<'info>,
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + 4024,
        seeds = [b"bet".as_ref()],
        bump,
    )]
    pub bet_account: Account<'info, BetState>,
    pub system_program: Program<'info, System>,
}

pub fn initialize_bet(ctx: Context<InitializeBet>, betting_end_time: i64) -> Result<()> {
    let bet = &mut ctx.accounts.bet_account;

    let timestamp = Clock::get()?.unix_timestamp;
    require!(timestamp < betting_end_time, HamsterBetError::IncorrectEndTime);
    // Update the bet state as new bet
    bet.new(betting_end_time);

    Ok(())
}