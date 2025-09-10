use anchor_lang::prelude::*;
use crate::states::BetState;

#[derive(Accounts)]
pub struct SettleBet<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [b"bet".as_ref()],
        bump,
    )]
    pub bet_account: Account<'info, BetState>,
    #[account(
        mut,
        constraint = user_token_account.mint == TOKEN_MINT_ADDRESS.parse::<Pubkey>().unwrap() @ HamsterBetError::InvalidTokenMint,
        constraint = user_token_account.owner == user.key() @ HamsterBetError::InvalidTokenOwner,
    )]
    pub user_token_account: Account<'info, TokenAccount>,
    
    #[account(
        mut,
        constraint = vault_token_account.mint == TOKEN_MINT_ADDRESS.parse::<Pubkey>().unwrap() @ HamsterBetError::InvalidTokenMint,
        constraint = vault_token_account.owner == bet_account.key() @ HamsterBetError::InvalidTokenOwner,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn initialize_bet(ctx: Context<InitializeBet>, betting_end_time: i64) -> Result<()> {
    let bet = &mut ctx.accounts.bet_account;
    
    let timestamp = Clock::get()?.unix_timestamp;


    // Update the bet state as new bet
    bet.new();
    bet.betting_end_time = betting_end_time;

    Ok(())
}