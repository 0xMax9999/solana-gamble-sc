use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct BetState {
    pub bettors: Vec<Pubkey>,       // Public keys of participating users
    pub bets: Vec<u64>,             // Corresponding bet amounts
    pub bet_numbers: Vec<u64>,       // Hamster numbers bet on
    pub bettor_count: u64,          // Total number of bettors
    pub total_pot: u64,             // Sum of all bets placed
    pub betting_end_time: i64,      // The End time of the betting
}

impl BetState {
    pub fn new(&mut self, betting_end_time: i64) {
        self.bettors = Vec::new();
        self.bets = Vec::new();
        self.bet_numbers = Vec::new();
        self.bettor_count = 0;
        self.total_pot = 0;
        self.betting_end_time = betting_end_time;
    }

    pub fn append(&mut self, bettor: Pubkey, bet: u64, bet_number: u64) {
        self.bettors.push(bettor);
        self.bets.push(bet);
        self.bet_numbers.push(bet_number);
        self.bettor_count += 1;
        self.total_pot += bet;
    }
}