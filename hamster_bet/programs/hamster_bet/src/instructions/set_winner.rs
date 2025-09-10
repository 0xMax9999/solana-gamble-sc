use anchor_lang::prelude::*;
use crate::{
    constants::ADMIN_WALLET,
    errors::HamsterBetError,
    states::BetState,
};

#[derive(Accounts)]
pub struct SetWinner<'info> {
    #[account(
        mut,
        constraint = user.key() == ADMIN_WALLET.parse::<Pubkey>().unwrap() @ HamsterBetError::InvalidAdmin
    )]
    pub user: Signer<'info>,
    #[account(
        mut,
        seeds = [b"bet".as_ref()],
        bump,
    )]
    pub bet_account: Account<'info, BetState>,
}

pub fn set_winner(ctx: Context<SetWinner>, winner_number: u16) -> Result<()> {
    let bet = &mut ctx.accounts.bet_account;

    let timestamp = Clock::get()?.unix_timestamp;
    // require!(timestamp > bet.betting_end_time, HamsterBetError::InvalidWinnerSetTime);

    require!(winner_number > 0 && winner_number <= 4, HamsterBetError::InvalidWinnerNumber);

    bet.winner_number = winner_number;

    Ok(())
}