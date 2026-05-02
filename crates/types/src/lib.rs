#![no_std]
use soroban_sdk::{contracttype, Address, Symbol, Vec};

#[contracttype]
#[derive(Clone)]
pub struct Recipient {
    pub address: Address,
    pub amount: i128,
    pub currency: Symbol,
}

#[contracttype]
#[derive(Clone)]
pub struct Payroll {
    pub id: u64,
    pub employer: Address,
    pub total_amount: i128,
    pub currency: Symbol,
    pub recipients: Vec<Recipient>,
    pub status: PayrollStatus,
}

#[contracttype]
#[derive(Clone, PartialEq)]
pub enum PayrollStatus {
    Pending,
    Approved,
    Executed,
    Cancelled,
}

#[contracttype]
#[derive(Clone)]
pub struct Escrow {
    pub id: u64,
    pub depositor: Address,
    pub beneficiary: Address,
    pub amount: i128,
    pub currency: Symbol,
    pub released: bool,
}

#[contracttype]
#[derive(Clone, PartialEq)]
pub enum ComplianceStatus {
    Whitelisted,
    Revoked,
    Pending,
}
