//-------------------------------------------------------------------------------
use crate::errors::VaultError;
use crate::events::DepositEvent;
use crate::state::Vault;
///
/// TASK: Implement the deposit functionality for the on-chain vault
///
/// Requirements:
/// - Verify that the user has enough balance to deposit
/// - Verify that the vault is not locked
/// - Transfer lamports from user to vault using CPI (Cross-Program Invocation)
/// - Emit a deposit event after successful transfer
///
///-------------------------------------------------------------------------------
use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke;
use anchor_lang::solana_program::system_instruction::transfer;

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(mut)]
    pub vault: Account<'info, Vault>,

    pub system_program: Program<'info, System>,
}

pub fn _deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    // TODO: Implement deposit functionality
    let user_ai = ctx.accounts.user.to_account_info();
    let vault_ai = ctx.accounts.vault.to_account_info();

    if ctx.accounts.vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    if **user_ai.lamports.borrow() < amount {
        return Err(VaultError::InsufficientBalance.into());
    }

    let ix = transfer(&user_ai.key, &vault_ai.key, amount);

    invoke(&ix, &[user_ai.clone(), vault_ai.clone(), ctx.accounts.system_program.to_account_info()])?;

    emit!(DepositEvent {
        amount,
        user: user_ai.key(),
        vault: vault_ai.key(),
    });
    Ok(())
}
