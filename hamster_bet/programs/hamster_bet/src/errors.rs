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
    
    #[msg("Arithmetic overflow occurred")]
    ArithmeticOverflow,

    #[msg("Winner Number is not valid")]
    InvalidWinnerNumber,

    #[msg("Winner Number is already set")]
    WinnerAlreadySet,

    #[msg("Winner Setting Time is not valid")]
    InvalidWinnerSetTime,

    #[msg("Not settling time")]
    NotSettleTime,

    #[msg("Never bet on this position")] 
    InvalidPositionBetAmount,

    #[msg("Invalid Bettor Key")]
    InvaildBettorKey,
}
