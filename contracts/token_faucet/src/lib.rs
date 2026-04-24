#![no_std]
use soroban_sdk::{contract, contractimpl, contracterror, token, Address, Env, Map, Symbol};

// Custom errors for better debugging and user feedback
#[contracterror]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    AlreadyClaimed = 3,
    InsufficientBalance = 4, // Optional: check contract balance if desired
}

// Storage keys (using Symbols for clarity and gas efficiency)
const INITIALIZED: Symbol = Symbol::new(&"initialized");
const CLAIMED: Symbol = Symbol::new(&"claimed");

// Claim amount: 1 XLM = 10_000_000 stroops (i128)
const CLAIM_AMOUNT: i128 = 10_000_000;

// Native XLM Stellar Asset Contract (SAC) address on Testnet.
// Get it dynamically or hardcode the known Testnet one:
// Run: `soroban lab token id --asset native --network testnet`
const NATIVE_TOKEN_ADDRESS: &str = "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC"; // Testnet XLM SAC (confirm with `soroban lab token id`)

#[contract]
pub struct TokenFaucet;

#[contractimpl]
impl TokenFaucet {
    /// Initialize the contract (call once by deployer).
    pub fn init(env: Env) {
        let storage = env.storage().instance();

        if storage.get(&INITIALIZED).unwrap_or(false) {
            panic_with_error!(&env, Error::AlreadyInitialized);
        }

        storage.set(&INITIALIZED, &true);

        // Optional: Bump storage lifetime (recommended for persistent data)
        storage.extend_ttl(100, 200); // Adjust based on expected usage
    }

    /// Claim 1 XLM from the faucet. Each address can claim **only once**.
    /// The contract must hold sufficient XLM (via SAC balance).
    pub fn claim(env: Env, user: Address) -> Result<bool, Error> {
        // User must authorize the claim
        user.require_auth();

        // Ensure contract is initialized
        if !env.storage().instance().get(&INITIALIZED).unwrap_or(false) {
            panic_with_error!(&env, Error::NotInitialized);
        }

        let mut claimed: Map<Address, bool> = env
            .storage()
            .instance()
            .get(&CLAIMED)
            .unwrap_or_else(|| Map::new(&env));

        if claimed.get(user.clone()).unwrap_or(false) {
            panic_with_error!(&env, Error::AlreadyClaimed);
        }

        // Mark as claimed first (prevents re-entrancy if transfer fails)
        claimed.set(user.clone(), true);
        env.storage().instance().set(&CLAIMED, &claimed);

        // Perform the XLM transfer using the Native Token SAC
        let native_address = Address::from_str(&env, NATIVE_TOKEN_ADDRESS);
        let token_client = token::TokenClient::new(&env, &native_address);

        // Transfer from contract to user
        token_client.transfer(
            &env.current_contract_address(), // from: faucet contract
            &user,                          // to: claimant
            &CLAIM_AMOUNT,
        );

        // Optional: Bump storage again after successful claim
        env.storage().instance().extend_ttl(100, 200);

        Ok(true)
    }

    /// Check if an address has already claimed
    pub fn has_claimed(env: Env, user: Address) -> bool {
        let claimed: Map<Address, bool> = env
            .storage()
            .instance()
            .get(&CLAIMED)
            .unwrap_or_else(|| Map::new(&env));
        claimed.get(user).unwrap_or(false)
    }

    /// Optional helper: Get the current XLM balance of the faucet (for monitoring)
    pub fn balance(env: Env) -> i128 {
        let native_address = Address::from_str(&env, NATIVE_TOKEN_ADDRESS);
        let token_client = token::TokenClient::new(&env, &native_address);
        token_client.balance(&env.current_contract_address())
    }
}