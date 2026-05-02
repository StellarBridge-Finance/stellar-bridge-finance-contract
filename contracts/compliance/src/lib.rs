#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env};
use types::ComplianceStatus;

#[contract]
pub struct ComplianceContract;

#[contractimpl]
impl ComplianceContract {
    /// Admin whitelists an address (KYC passed).
    pub fn whitelist(env: Env, admin: Address, user: Address) {
        admin.require_auth();
        env.storage()
            .persistent()
            .set(&user, &ComplianceStatus::Whitelisted);
    }

    /// Admin revokes a previously whitelisted address.
    pub fn revoke(env: Env, admin: Address, user: Address) {
        admin.require_auth();
        env.storage()
            .persistent()
            .set(&user, &ComplianceStatus::Revoked);
    }

    /// Returns true only if the address is whitelisted.
    pub fn is_allowed(env: Env, user: Address) -> bool {
        let status: ComplianceStatus = env
            .storage()
            .persistent()
            .get(&user)
            .unwrap_or(ComplianceStatus::Pending);
        status == ComplianceStatus::Whitelisted
    }

    /// Returns the raw compliance status for an address.
    pub fn get_status(env: Env, user: Address) -> ComplianceStatus {
        env.storage()
            .persistent()
            .get(&user)
            .unwrap_or(ComplianceStatus::Pending)
    }
}
