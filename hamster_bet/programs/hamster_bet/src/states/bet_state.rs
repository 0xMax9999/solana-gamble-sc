use anchor_lang::prelude::*;
use crate::errors::HamsterBetError;

#[account]
#[derive(Default)]
pub struct BetState {
    pub bettors: Vec<Pubkey>,       // Public keys of participating users
    pub bets: Vec<u64>,             // Corresponding bet amounts
    pub bet_numbers: Vec<u16>,      // Hamster numbers bet on
    pub position_bets: Vec<u64>,    // Total bets on a position
    pub bettor_count: u64,          // Total number of bettors
    pub total_pot: u64,             // Sum of all bets placed
    pub betting_end_time: i64,      // The End time of the betting
    pub winner_number: u16,         // The number of the winner
}

impl BetState {
    pub fn new(&mut self, betting_end_time: i64) {
        self.bettors = Vec::new();
        self.bets = Vec::new();
        self.bet_numbers = Vec::new();
        self.position_bets = Vec::new();
        self.bettor_count = 0;
        self.total_pot = 0;
        self.betting_end_time = betting_end_time;
        self.winner_number = 0;
    }

    pub fn append(&mut self, bettor: Pubkey, bet_amount: u64, bet_number: u16) -> Result<()> {
        self.bettors.push(bettor);
        self.bets.push(bet_amount);
        self.bet_numbers.push(bet_number);

        let position = bet_number as usize;
        while self.position_bets.len() <= position {
            self.position_bets.push(0);
        }
        
        // Add the bet_amount amount to the specified position
        self.position_bets[position] = self.position_bets[position].checked_add(bet_amount)
            .ok_or(HamsterBetError::ArithmeticOverflow)?;
        
        // Update total pot
        self.total_pot = self.total_pot.checked_add(bet_amount)
            .ok_or(HamsterBetError::ArithmeticOverflow)?;

        self.bettor_count += 1;

        Ok(())
    }
}