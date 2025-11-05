use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;

pub use instructions::*;
declare_id!("2DueGUQWCTjFWidjKvRFG8j4UpzT5Rsu8ujpddxfx3vb");

#[program]
pub mod test_vault {

    use super::*;

    pub fn initialize(ctx: Context<InitializeVault>) -> Result<()> {
        initialize_vault::init_vault_handler(ctx)
    }

    pub fn initialize_user(ctx: Context<InitializeUser>) -> Result<()> {
        initialize_user::init_user_handler(ctx)
    }

    pub fn deposit_wsol(ctx: Context<DepositWsol>, amount: u64) -> Result<()> {
        deposit_wsol::deposit_wsol_handler(ctx, amount)
    }

    pub fn withdraw_wsol(ctx: Context<WithdrawWsol>, amount: u64) -> Result<()> {
        withdraw_wsol::withdraw_wsol_handler(ctx, amount)
    }

    pub fn deposit_usdc(ctx: Context<DepositUsdc>, amount: u64) -> Result<()> {
        deposit_usdc::deposit_usdc_handler(ctx, amount)
    }

    pub fn withdraw_usdc(ctx: Context<WithdrawUsdc>, amount: u64) -> Result<()> {
        withdraw_usdc::withdraw_usdc_handler(ctx, amount)
    }
}
