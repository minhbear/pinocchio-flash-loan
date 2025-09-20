use pinocchio::{
  account_info::AccountInfo, entrypoint, program_error::ProgramError, pubkey::Pubkey, ProgramResult,
};
entrypoint!(process_instruction);

pub mod instructions;
pub use instructions::*;

pinocchio_pubkey::declare_id!("22222222222222222222222222222222222222222222");

fn process_instruction(
  _program_id: &Pubkey,
  accounts: &[AccountInfo],
  instruction_data: &[u8],
) -> ProgramResult {
  match instruction_data.split_first() {
    Some((Loan::DISCRIMINATOR, data)) => Loan::try_from((data, accounts))?.process(),
    Some((Repay::DISCRIMINATOR, _)) => Repay::try_from(accounts)?.process(),
    _ => Err(ProgramError::InvalidAccountData),
  }
}
