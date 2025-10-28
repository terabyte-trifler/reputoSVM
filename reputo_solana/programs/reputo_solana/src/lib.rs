use anchor_lang::prelude::*;

declare_id!("Reputo1111111111111111111111111111111111111");

#[program]
pub mod reputo {
    use super::*;

    pub fn initialize_config(
        ctx: Context<InitializeConfig>,
        arcium_program: Pubkey,
    ) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.authority = *ctx.accounts.authority.key;
        config.arcium_program = arcium_program;
        Ok(())
    }

    pub fn register_user(ctx: Context<RegisterUser>) -> Result<()> {
        let user = &mut ctx.accounts.user_account;
        user.owner = *ctx.accounts.user.key;
        user.is_verified = false;
        user.credit_score = 0;
        user.loan_count = 0;
        Ok(())
    }

    pub fn mark_verified(ctx: Context<MarkVerified>) -> Result<()> {
        let user = &mut ctx.accounts.user_account;
        require!(user.owner == *ctx.accounts.user.key, CustomError::Unauthorized);
        user.is_verified = true;
        Ok(())
    }

    pub fn request_loan(
        ctx: Context<RequestLoan>,
        principal: u64,
        interest_bps: u16,
        collateral: u64,
    ) -> Result<()> {
        let user = &mut ctx.accounts.user_account;
        require!(user.is_verified, CustomError::UserNotVerified);
        require!(user.owner == *ctx.accounts.user.key, CustomError::Unauthorized);

        let loan = &mut ctx.accounts.loan_account;
        loan.borrower = *ctx.accounts.user.key;
        loan.principal = principal;
        loan.interest_bps = interest_bps;
        loan.outstanding = principal;
        loan.collateral = collateral;
        loan.auto_repay_enabled = false;
        loan.repay_accumulator = 0;

        // TODO: delegate LoanAccount to MagicBlock TEE session after loan creation
        // Inputs to pass: loan_account pubkey, user pubkey, loan metadata

        user.loan_count += 1;

        Ok(())
    }

    pub fn compute_score(ctx: Context<ComputeScore>) -> Result<()> {
        let user = &mut ctx.accounts.user_account;
        require!(user.owner == *ctx.accounts.user.key, CustomError::Unauthorized);

        // TODO: integrate Arcium MPC call here
        // Future: use user wallet address + tx count + collateral amount as inputs

        user.credit_score = 75; // Placeholder until Arcium logic
        Ok(())
    }

    pub fn repay_loan(ctx: Context<RepayLoan>, amount: u64) -> Result<()> {
        let loan = &mut ctx.accounts.loan_account;
        require!(loan.borrower == *ctx.accounts.user.key, CustomError::Unauthorized);
        loan.outstanding = loan.outstanding.saturating_sub(amount);
        loan.repay_accumulator = loan.repay_accumulator.saturating_add(amount);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(init, payer = authority, space = 8 + Config::SIZE)]
    pub config: Account<'info, Config>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct RegisterUser<'info> {
    #[account(init, seeds = [b"user", user.key().as_ref()], bump, payer = user, space = 8 + UserAccount::SIZE)]
    pub user_account: Account<'info, UserAccount>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct MarkVerified<'info> {
    #[account(mut, seeds = [b"user", user.key().as_ref()], bump)]
    pub user_account: Account<'info, UserAccount>,

    #[account(mut)]
    pub user: Signer<'info>,
}

#[derive(Accounts)]
pub struct RequestLoan<'info> {
    #[account(mut, seeds = [b"user", user.key().as_ref()], bump)]
    pub user_account: Account<'info, UserAccount>,

    #[account(init, seeds = [b"loan", user.key().as_ref(), &[user_account.loan_count]], bump, payer = user, space = 8 + LoanAccount::SIZE)]
    pub loan_account: Account<'info, LoanAccount>,

    #[account(mut)]
    pub user: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ComputeScore<'info> {
    #[account(mut, seeds = [b"user", user.key().as_ref()], bump)]
    pub user_account: Account<'info, UserAccount>,

    #[account(mut)]
    pub user: Signer<'info>,
}

#[derive(Accounts)]
pub struct RepayLoan<'info> {
    #[account(mut, seeds = [b"loan", user.key().as_ref(), &[loan_account.repay_accumulator as u8]], bump)]
    pub loan_account: Account<'info, LoanAccount>,

    #[account(mut)]
    pub user: Signer<'info>,
}

#[account]
pub struct Config {
    pub authority: Pubkey,
    pub arcium_program: Pubkey,
}

impl Config {
    pub const SIZE: usize = 32 + 32;
}

#[account]
pub struct UserAccount {
    pub owner: Pubkey,
    pub is_verified: bool,
    pub credit_score: u16,
    pub loan_count: u8,
}

impl UserAccount {
    pub const SIZE: usize = 32 + 1 + 2 + 1;
}

#[account]
pub struct LoanAccount {
    pub borrower: Pubkey,
    pub principal: u64,
    pub interest_bps: u16,
    pub outstanding: u64,
    pub collateral: u64,
    pub auto_repay_enabled: bool,
    pub repay_accumulator: u64,
}

impl LoanAccount {
    pub const SIZE: usize = 32 + 8 + 2 + 8 + 8 + 1 + 8;
}

#[error_code]
pub enum CustomError {
    #[msg("User is not verified to take loans.")]
    UserNotVerified,
    #[msg("User is not authorized to perform this action.")]
    Unauthorized,
}