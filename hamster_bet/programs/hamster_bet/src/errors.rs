use anchor_lang::prelude::*;

#[error_code]
pub enum HamsterBetError {
    #[msg("Betting End Time is in the past")]
    IncorrectEndTime,

    #[msg("Only Admin can initialize the bet")]
    InvalidAdmin,

    #[msg("Invalid Token Mint")]
    InvalidTokenMint,

    #[msg("Invalid Token Owner")]
    InvalidTokenOwner,

    #[msg("Invalid Token Amount")]
    InvalidTokenAmount,
    
    #[msg("Betting is already ended")]
    BettingEnded,
}
