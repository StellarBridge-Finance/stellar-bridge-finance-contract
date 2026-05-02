#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Symbol};
use types::Escrow;

const ESCROW_SEQ: &str = "ESCROW_SEQ";

fn next_id(env: &Env) -> u64 {
    let id: u64 = env.storage().instance().get(&ESCROW_SEQ).unwrap_or(0);
    env.storage().instance().set(&ESCROW_SEQ, &(id + 1));
    id
}

#[contract]
pub struct EscrowContract;

#[contractimpl]
impl EscrowContract {
    /// Depositor locks funds into escrow. Returns escrow ID.
    pub fn create_escrow(
        env: Env,
        depositor: Address,
        beneficiary: Address,
        amount: i128,
        currency: Symbol,
    ) -> u64 {
        depositor.require_auth();
        let id = next_id(&env);
        let escrow = Escrow {
            id,
            depositor,
            beneficiary,
            amount,
            currency,
            released: false,
        };
        env.storage().persistent().set(&id, &escrow);
        id
    }

    /// Releases funds to beneficiary. Only depositor can call.
    pub fn release(env: Env, depositor: Address, id: u64) {
        depositor.require_auth();
        let mut escrow: Escrow = env.storage().persistent().get(&id).unwrap();
        assert!(!escrow.released, "already released");
        assert!(escrow.depositor == depositor, "unauthorized");
        escrow.released = true;
        env.storage().persistent().set(&id, &escrow);
        env.events().publish(
            (Symbol::new(&env, "escrow_released"), id),
            escrow.amount,
        );
    }

    /// Refunds depositor — only callable by depositor before release.
    pub fn refund(env: Env, depositor: Address, id: u64) {
        depositor.require_auth();
        let mut escrow: Escrow = env.storage().persistent().get(&id).unwrap();
        assert!(!escrow.released, "already released");
        assert!(escrow.depositor == depositor, "unauthorized");
        escrow.released = true; // mark consumed so it can't be double-refunded
        env.storage().persistent().set(&id, &escrow);
        env.events().publish(
            (Symbol::new(&env, "escrow_refunded"), id),
            escrow.amount,
        );
    }

    /// Returns escrow record.
    pub fn get_escrow(env: Env, id: u64) -> Escrow {
        env.storage().persistent().get(&id).unwrap()
    }
}
