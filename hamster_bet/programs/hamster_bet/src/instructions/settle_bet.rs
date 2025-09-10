use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};
use crate::{
    states::BetState,
    errors::HamsterBetError,
    constants::{TOKEN_MINT_ADDRESS, ADMIN_WALLET},
};

#[derive(Accounts)]
pub struct SettleBet<'info> {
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

    /// CHECK: This is the vault account
    #[account(
        mut,
        seeds = [b"vault".as_ref()],
        bump,
    )]
    pub vault: AccountInfo<'info>,

    #[account(mut)]
    pub bettor: SystemAccount<'info>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = bettor,
    )]
    pub user_token_account: Account<'info, TokenAccount>,
    
    #[account(
        mut,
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

pub fn settle_bet(ctx: Context<SettleBet>) -> Result<()> {
    let bet = &mut ctx.accounts.bet_account;
    let bettor = &mut ctx.accounts.bettor;

    // Ensure the bet is settled after the betting end time
    let timestamp = Clock::get()?.unix_timestamp;
    // require!(timestamp > bet.betting_end_time, HamsterBetError::NotSettleTime);
    require!(bet.winner_number > 0, HamsterBetError::InvalidWinnerNumber);
    
    // Get the bet amount for the winner number
    let position_bet_amount = bet.position_bets[(bet.winner_number -1) as usize];

    if position_bet_amount == 0 {
        require!(ctx.accounts.user.key() == ctx.accounts.bettor.key(), HamsterBetError::InvaildBettorKey);

        let seeds = &[b"vault".as_ref(), &[ctx.bumps.vault]];
        let signer = &[&seeds[..]];

        // Transfer Token from vault to user
        let cpi_accounts = Transfer {
            from: ctx.accounts.vault_token_account.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.vault.to_account_info(),
        };
                
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer
        );
        
        token::transfer(cpi_ctx, bet.total_pot)?;

    } else {
        for i in 0..bet.bettors.len() {
            if bet.bet_numbers[i] == bet.winner_number-1 && bet.bets[i] > 0 && bet.bettors[i] == bettor.key() {
    
                let reward_amount = bet.bets[i] * bet.total_pot / position_bet_amount;
                
                let seeds = &[b"vault".as_ref(), &[ctx.bumps.vault]];
                let signer = &[&seeds[..]];
    
                // Transfer Token from vault to user
                let cpi_accounts = Transfer {
                    from: ctx.accounts.vault_token_account.to_account_info(),
                    to: ctx.accounts.user_token_account.to_account_info(),
                    authority: ctx.accounts.vault.to_account_info(),
                };
                        
                let cpi_ctx = CpiContext::new_with_signer(
                    ctx.accounts.token_program.to_account_info(),
                    cpi_accounts,
                    signer
                );
                
                token::transfer(cpi_ctx, reward_amount)?;
    
                bet.bettors[i] = Pubkey::default();
                bet.bets[i] = 0;
                
                msg!("Bet settled successfully! User: {}, Amount: {}, Bet Number: {}", 
                     bettor.key(), reward_amount, bet.winner_number);
            }
        }   
    }


    Ok(())
}       