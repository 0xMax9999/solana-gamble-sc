use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};
use crate::{
    states::BetState,
    errors::HamsterBetError,
    constants::TOKEN_MINT_ADDRESS,
};

#[derive(Accounts)]
pub struct PlaceBet<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        mut,
        seeds = [b"bet".as_ref()],
        bump,
    )]
    pub bet_account: Account<'info, BetState>,

    /// CHECK: This is the vault account
    #[account(
        mut,
        seeds = [b"vault".as_ref()],
        bump,
    )]
    pub vault: AccountInfo<'info>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = user,
    )]
    pub user_token_account: Account<'info, TokenAccount>,
    
    #[account(
        init_if_needed,
        payer = user,
        seeds = [b"vault".as_ref(), mint.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = vault,
    )]
    pub vault_token_account: Account<'info, TokenAccount>,

    #[account(
        mut,
        // constraint = mint.key() == TOKEN_MINT_ADDRESS.parse::<Pubkey>().unwrap() @ HamsterBetError::InvalidTokenMint,
    )]
    pub mint: Account<'info, Mint>,
    
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn place_bet(ctx: Context<PlaceBet>, bet_number: u16, bet_amount: u64) -> Result<()> {
    let bet = &mut ctx.accounts.bet_account;

    let timestamp = Clock::get()?.unix_timestamp;
    require!(timestamp < bet.betting_end_time, HamsterBetError::BettingEnded);

    // Transfer tokens from user to vault
    let cpi_accounts = Transfer {
        from: ctx.accounts.user_token_account.to_account_info(),
        to: ctx.accounts.vault_token_account.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    
    let cpi_ctx = CpiContext::new(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
    );
    
    token::transfer(cpi_ctx, bet_amount)?;
    
    // Add the bet to the bet state
    bet.append(ctx.accounts.user.key(), bet_amount, bet_number)?;
    
    msg!("Bet placed successfully! User: {}, Amount: {}, Bet Number: {}", 
         ctx.accounts.user.key(), bet_amount, bet_number);

    Ok(())
}