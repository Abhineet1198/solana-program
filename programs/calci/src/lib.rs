use anchor_lang::prelude::*;

declare_id!("7pSzSU7Vz4xTbw8ne4CjVdNTd6vhpCX9TB8HSKR9dCqG");

#[program]
pub mod calci {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.cali_acc.cal_result = 0;
        ctx.accounts.cali_acc.payer = ctx.accounts.payer.key();

        msg!("Greetings from calculator program: {:?}", ctx.program_id);

        Ok(())
    }

    pub fn add(ctx: Context<Add>, a: u8, b: u8) -> Result<()> {
        ctx.accounts.cali_acc.cal_result = a + b;

        msg!(
            "Addition result is: {}",
            ctx.accounts.cali_acc.cal_result
        );

        Ok(())
    }

    pub fn sub(ctx: Context<Sub>, a: u8, b: u8) -> Result<()> {
        require!(a >= b, ErrorCode::Underflow);
        ctx.accounts.cali_acc.cal_result = a - b;

        msg!(
            "Substraction result is: {}",
            ctx.accounts.cali_acc.cal_result
        );

        Ok(())
    }

    pub fn mult(ctx: Context<Mult>, a: u8, b: u8) -> Result<()> {
        ctx.accounts.cali_acc.cal_result = a * b;

        msg!(
            "Multiplication result is: {}",
            ctx.accounts.cali_acc.cal_result
        );

        Ok(())
    }

    pub fn div(ctx: Context<Div>, a: u8, b: u8) -> Result<()> {
        require!(b != 0, ErrorCode::DivisionByZero);
        ctx.accounts.cali_acc.cal_result = a / b;

        msg!(
            "Division result is: {}",
            ctx.accounts.cali_acc.cal_result
        );

        Ok(())
    }
}

#[account]
#[derive(InitSpace)]

pub struct Calculator {
    pub cal_result: u8,
    pub payer: Pubkey,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        space = 8 + Calculator::INIT_SPACE,
        seeds = [b"calculator".as_ref(), payer.key().as_ref()],
        bump
    )]
    pub cali_acc: Account<'info, Calculator>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Add<'info> {
    #[account(mut)]
    pub cali_acc: Account<'info, Calculator>,
}

#[derive(Accounts)]
pub struct Sub<'info> {
    #[account(mut)]
    pub cali_acc: Account<'info, Calculator>,
}

#[derive(Accounts)]
pub struct Mult<'info> {
    #[account(mut)]
    pub cali_acc: Account<'info, Calculator>,
}

#[derive(Accounts)]
pub struct Div<'info> {
    #[account(mut)]
    pub cali_acc: Account<'info, Calculator>,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Underflow error: a is less than b")]
    Underflow,

    #[msg("Division by zero is not allowed")]
    DivisionByZero,
}

