# StellarBridge Finance — Smart Contracts

Soroban smart contracts powering the StellarBridge cross-border payroll network on Stellar. Handles payroll batch management, escrow fund locking, and on-chain KYC/AML compliance.

Part of the **StellarBridge Finance** monorepo:
- [`stellar-bridge-finance-contract`](https://github.com/StellarBridge-Finance/stellar-bridge-finance-contract) ← you are here
- [`stellar-bridge-backend`](https://github.com/StellarBridge-Finance/stellar-bridge-backend)
- [`stellar-bridge-finance-frontend`](https://github.com/StellarBridge-Finance/stellar-bridge-finance-frontend)

---

## Contracts

| Contract | Description |
|---|---|
| `contracts/payroll` | Create, approve, and execute payroll batches |
| `contracts/escrow` | Lock employer funds before distribution |
| `contracts/compliance` | On-chain KYC/AML whitelist registry |
| `crates/types` | Shared types used across all contracts |

---

## Architecture

```
Employer (Frontend)
      ↓  REST API
  Backend (NestJS)
      ↓  Soroban RPC
  ┌─────────────────────────────┐
  │  Payroll Contract           │  ← stores batch, emits payroll_executed
  │  Escrow Contract            │  ← locks funds, releases after approval
  │  Compliance Contract        │  ← KYC gate before any payment
  └─────────────────────────────┘
      ↓  PathPaymentStrictSend
  Stellar Network (DEX / Anchors)
      ↓
  Employee Wallets (NGN, KES, USD...)
```

The backend orchestrates everything — contracts store state and emit events, the backend builds and submits actual Stellar payment transactions.

---

## Contract Interfaces

### Payroll
```rust
fn create_payroll(employer, recipients, currency, total_amount) -> u64
fn approve_payroll(caller, id)
fn execute_payroll(caller, id)   // emits payroll_executed event
fn get_status(id) -> Payroll
```

### Escrow
```rust
fn create_escrow(depositor, beneficiary, amount, currency) -> u64
fn release(depositor, id)        // emits escrow_released event
fn refund(depositor, id)         // emits escrow_refunded event
fn get_escrow(id) -> Escrow
```

### Compliance
```rust
fn whitelist(admin, user)
fn revoke(admin, user)
fn is_allowed(user) -> bool
fn get_status(user) -> ComplianceStatus
```

---

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) + `wasm32-unknown-unknown` target
- [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/install-stellar-cli)

```bash
rustup target add wasm32-unknown-unknown
```

### Build

```bash
cargo build --target wasm32-unknown-unknown --release
```

### Deploy to Testnet

```bash
# Deploy each contract and save the returned contract ID
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/payroll.wasm \
  --source <YOUR_SECRET_KEY> \
  --network testnet

# Repeat for escrow and compliance
```

Set the returned IDs in your backend `.env`:

```env
SOROBAN_RPC_URL=https://soroban-testnet.stellar.org
STELLAR_NETWORK_PASSPHRASE="Test SDF Network ; September 2015"
PAYROLL_CONTRACT_ID=C...
ESCROW_CONTRACT_ID=C...
COMPLIANCE_CONTRACT_ID=C...
ADMIN_SECRET_KEY=S...
```

---

## Project Status

| Phase | Status |
|---|---|
| Payroll contract | ✅ Done |
| Escrow contract | ✅ Done |
| Compliance contract | ✅ Done |
| Shared types | ✅ Done |
| Streaming salary contract | 🔜 Planned |
| Token transfer integration | 🔜 Planned |
| Contract tests | 🔜 Planned |
| Anchor off-ramp hooks | 🔜 Planned |

See [`AI.md`](./AI.md) for full integration guide with the backend and frontend repos.

---

## License

MIT
