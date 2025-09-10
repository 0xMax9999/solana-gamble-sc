use anchor_lang::prelude::*;

declare_id!("GfMU8NLFx22v6Gegj4C8qS2NRJXYpUndXbXejowcpCtE");

#[program]
pub mod hamster_bet {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
