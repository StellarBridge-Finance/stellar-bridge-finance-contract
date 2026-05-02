#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Symbol, Vec};
use types::{Payroll, PayrollStatus, Recipient};

const PAYROLL_SEQ: &str = "PAYROLL_SEQ";

fn next_id(env: &Env) -> u64 {
    let id: u64 = env.storage().instance().get(&PAYROLL_SEQ).unwrap_or(0);
    env.storage().instance().set(&PAYROLL_SEQ, &(id + 1));
    id
}

#[contract]
pub struct PayrollContract;

#[contractimpl]
impl PayrollContract {
    /// Employer creates a payroll batch. Returns the payroll ID.
    pub fn create_payroll(
        env: Env,
        employer: Address,
        recipients: Vec<Recipient>,
        currency: Symbol,
        total_amount: i128,
    ) -> u64 {
        employer.require_auth();
        let id = next_id(&env);
        let payroll = Payroll {
            id,
            employer,
            total_amount,
            currency,
            recipients,
            status: PayrollStatus::Pending,
        };
        env.storage().persistent().set(&id, &payroll);
        id
    }

    /// Admin/employer approves a pending payroll.
    pub fn approve_payroll(env: Env, caller: Address, id: u64) {
        caller.require_auth();
        let mut payroll: Payroll = env.storage().persistent().get(&id).unwrap();
        assert!(payroll.status == PayrollStatus::Pending, "not pending");
        payroll.status = PayrollStatus::Approved;
        env.storage().persistent().set(&id, &payroll);
    }

    /// Executes an approved payroll — marks it executed.
    /// Actual token transfers are orchestrated by the backend via Stellar path payments.
    pub fn execute_payroll(env: Env, caller: Address, id: u64) {
        caller.require_auth();
        let mut payroll: Payroll = env.storage().persistent().get(&id).unwrap();
        assert!(payroll.status == PayrollStatus::Approved, "not approved");
        payroll.status = PayrollStatus::Executed;
        env.storage().persistent().set(&id, &payroll);
        env.events().publish(
            (Symbol::new(&env, "payroll_executed"), id),
            payroll.total_amount,
        );
    }

    /// Returns the current payroll record.
    pub fn get_status(env: Env, id: u64) -> Payroll {
        env.storage().persistent().get(&id).unwrap()
    }
}
