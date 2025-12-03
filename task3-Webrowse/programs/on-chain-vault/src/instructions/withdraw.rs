//-------------------------------------------------------------------------------
use crate::errors::VaultError;
use crate::events::WithdrawEvent;
use crate::state::Vault;
///
/// TASK: Implement the withdraw functionality for the on-chain vault
///
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
///
///-------------------------------------------------------------------------------
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub vault_authority: Signer<'info>,

    #[account(
    mut,
    seeds = [b"vault", vault_authority.key().as_ref()],
    bump
    )]
    pub vault: Account<'info, Vault>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &mut ctx.accounts.vault;
    let vault_ai = vault.to_account_info();
    let authority_ai = ctx.accounts.vault_authority.to_account_info();

    if vault.locked {
        return Err(VaultError::VaultLocked.into());
    }

    let vault_balance = **vault_ai.lamports.borrow();   
    if vault_balance < amount {
        return Err(VaultError::InsufficientBalance.into());
    }

    let new_vault_balance = vault_balance.checked_sub(amount).ok_or(VaultError::Overflow)?;
    let new_authority_balance = (**authority_ai.lamports.borrow()).checked_add(amount).ok_or(VaultError::Overflow)?;

    **vault_ai.lamports.borrow_mut() = new_vault_balance;
    **authority_ai.lamports.borrow_mut() = new_authority_balance;

    emit!(WithdrawEvent {
        amount,
        vault: vault_ai.key(),
        vault_authority: authority_ai.key(),
    });
    Ok(())
}
