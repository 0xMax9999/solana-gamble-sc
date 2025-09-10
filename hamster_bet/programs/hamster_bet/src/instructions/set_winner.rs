use anchor_lang::prelude::*;
use crate::{
    constants::{ADMIN_WALLET, MAX_BET_NUMBER},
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

    // Ensure the set winner is not in the betting period
    let timestamp = Clock::get()?.unix_timestamp;
    // require!(timestamp > bet.betting_end_time, HamsterBetError::InvalidWinnerSetTime);

    // Ensure the winner number is valid
    require!(winner_number > 0 && winner_number <= MAX_BET_NUMBER, HamsterBetError::InvalidWinnerNumber);
    
    // Ensure the winner number is not already set      
    require!(bet.winner_number == 0, HamsterBetError::WinnerAlreadySet);

    // Ensure the position_bets array has enough elements for the winner number
    if bet.position_bets.len() < MAX_BET_NUMBER as usize {
        while bet.position_bets.len() < MAX_BET_NUMBER as usize {
            bet.position_bets.push(0);
        }
    }

    // Set the winner number
    bet.winner_number = winner_number;

    Ok(())
}