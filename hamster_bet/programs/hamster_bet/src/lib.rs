use anchor_lang::prelude::*;

pub mod instructions;
pub mod states;
pub mod constants;
pub mod errors;

use instructions::*;


declare_id!("GfMU8NLFx22v6Gegj4C8qS2NRJXYpUndXbXejowcpCtE");

#[program]
pub mod hamster_bet {
    use super::*;

    pub fn initialize_bet(ctx: Context<InitializeBet>, betting_end_time: i64) -> Result<()> {
        instructions::initialize_bet(ctx, betting_end_time)
    }

    pub fn place_bet(ctx: Context<PlaceBet>, bet_number: u16, bet_amount: u64) -> Result<()> {
        instructions::place_bet(ctx, bet_number, bet_amount)
    }

    pub fn set_winner(ctx: Context<SetWinner>, winner_number: u16) -> Result<()> {
        instructions::set_winner(ctx, winner_number)
    }

    pub fn settle_bet(ctx: Context<SettleBet>) -> Result<()> {
        instructions::settle_bet(ctx)
    }
}
