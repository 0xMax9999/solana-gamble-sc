use anchor_lang::prelude::*;
use std::mem::size_of;

declare_id!("GfMU8NLFx22v6Gegj4C8qS2NRJXYpUndXbXejowcpCtE");

#[program]
pub mod hamster_bet {
    use super::*;

    pub fn create_bet(ctx: Context<CreateBet>) -> Result<()> {
        let bet = &mut ctx.accounts.bet_account;
        
        // Initialize the arrays with default values
        bet.new();

        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateBet<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + 4024, // 8 bytes for the account discriminator, 32 bytes for the user address, 32 bytes for the bet amount
        seeds = [b"bet".as_ref()], // The seeds for the bet account
        bump, // The bump for the bet account
    )]
    pub bet_account: Account<'info, BetState>,
    pub system_program: Program<'info, System>,
}


#[account]
#[derive(Default)]
pub struct BetState {
    pub bettors: Vec<Pubkey>,       // Public keys of participating users
    pub bets: Vec<u64>,             // Corresponding bet amounts
    pub bettor_count: u64,          // Total number of bettors
    pub total_pot: u64,             // Sum of all bets placed
}

impl BetState {
    pub fn new(&mut self) {
        self.bettors = Vec::new();
        self.bets = Vec::new();
        self.bettor_count = 0;
        self.total_pot = 0;
    }

    pub fn append(&mut self, bettor: Pubkey, bet: u64) {
        self.bettors.push(bettor);
        self.bets.push(bet);
        self.bettor_count += 1;
        self.total_pot += bet;
    }
}