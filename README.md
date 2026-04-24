Here's a **clean, modern, and well-structured refactor** of your `README.md`. It reflects the improvements from the refactored contract code (proper XLM transfer via SAC, better error handling, storage best practices, etc.).

### Refactored `README.md`

```markdown
# Stellar Token Faucet

A simple Soroban smart contract that lets users claim **1 XLM** once per address on Stellar Testnet.

## Project Description

This beginner-friendly dApp demonstrates core Soroban concepts:
- Writing secure Rust smart contracts
- Persistent storage with `Map<Address, bool>`
- User authentication (`require_auth()`)
- Interacting with the **Stellar Asset Contract (SAC)** for native XLM transfers

The faucet ensures each address can claim exactly **1 XLM (10,000,000 stroops)** only once, with claim status stored permanently on-chain.

## Features

- One-time claim per address (enforced on-chain)
- Secure XLM transfer using the official Stellar Asset Contract (SAC)
- Clear error handling with custom error types
- Storage TTL extension for reliability
- Helper function to check faucet balance

## Contract Details

- **Network**: Stellar Testnet
- **Claim Amount**: 1 XLM
- **Limit**: 1 claim per address
- **Current Contract ID**: `CCNRXQFUOQMZBJ3YPQ2F4T6TESSQKFSJOAPMMMGG3P3PQ4F326B2LKCN`

## Project Structure

```
.
├── contracts/
│   └── token_faucet/
│       ├── src/
│       │   └── lib.rs          # Main contract logic
│       ├── Cargo.toml
│       └── Makefile
├── Cargo.toml                     # Workspace configuration
└── README.md
```

## Prerequisites

- Rust (stable)
- Stellar CLI (`stellar`)
- `soroban` CLI (installed via `cargo install soroban-cli`)
- Docker (for WASM builds, if using the Makefile)

## Build & Deploy

### 1. Build the Contract

```bash
cd contracts/token_faucet
make build
# or
cargo build --target wasm32v1-none --release
```

The WASM file will be at `target/wasm32v1-none/release/token_faucet.wasm`.

### 2. Deploy to Testnet

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/token_faucet.wasm \
  --source <YOUR_DEPLOYER_SECRET_OR_ALIAS> \
  --network testnet
```

Save the returned **Contract ID** (starts with `C...`).

### 3. Initialize the Contract

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <DEPLOYER_SECRET_OR_ALIAS> \
  --network testnet \
  -- init
```

### 4. Fund the Faucet with XLM

Send XLM **directly** to the contract address (not through a contract call):

```bash
# Using Stellar CLI
stellar account fund --destination <CONTRACT_ID> --amount 100 --network testnet

# Or use Stellar Laboratory / Freighter wallet to send XLM to the contract's C... address
```

## Usage

### Check if an address has claimed

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- has_claimed \
  --user <USER_ADDRESS>
```

### Claim 1 XLM

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --source <USER_SECRET_OR_ALIAS> \
  --network testnet \
  -- claim \
  --user <USER_ADDRESS>
```

### Check Faucet Balance (optional helper)

```bash
stellar contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- balance
```

## Contract Functions

| Function       | Description                                      | Auth Required |
|----------------|--------------------------------------------------|---------------|
| `init()`       | Initialize the contract (call once)              | Deployer      |
| `claim(user)`  | Claim 1 XLM (one time only per address)          | User          |
| `has_claimed(user)` | Check claim status                           | No            |
| `balance()`    | Return current XLM balance of the faucet         | No            |

## How It Works

1. Deployer deploys and initializes the contract.
2. Deployer (or anyone) funds the contract address with XLM.
3. User calls `claim()` — the contract:
   - Verifies the user hasn't claimed before
   - Marks the address as claimed
   - Transfers **1 XLM** from the contract to the user using the Native XLM Stellar Asset Contract (SAC)
4. All claim records persist on-chain.

## Development Notes

- The native XLM address is obtained via:  
  `soroban lab token id --asset native --network testnet`  
  Update the constant in `lib.rs` if needed (it rarely changes).

- Storage uses instance storage with TTL bumping for long-term persistence.

- Custom errors provide clear feedback instead of generic panics.


