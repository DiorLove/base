use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};

use predx_primitives::{NativeToken, Nonce};
use predx_storage::{columns, Database, db::StorageError};

/// Per-account state stored in the state DB.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct AccountState {
    pub nonce: Nonce,
    /// ETH balance (18 decimals).
    pub eth_balance: u128,
    /// USDC balance (6 decimals).
    pub usdc_balance: u128,
    /// USDT balance (6 decimals).
    pub usdt_balance: u128,
    /// Code hash (zero for EOAs).
    pub code_hash: [u8; 32],
    /// Daily gasless transfer usage (resets daily).
    pub daily_gasless_used: u128,
    /// Day index for gasless tracking.
    pub gasless_day: u64,
}

impl Default for AccountState {
    fn default() -> Self {
        Self {
            nonce: 0,
            eth_balance: 0,
            usdc_balance: 0,
            usdt_balance: 0,
            code_hash: [0u8; 32],
            daily_gasless_used: 0,
            gasless_day: 0,
        }
    }
}

impl AccountState {
    pub fn balance(&self, token: NativeToken) -> u128 {
        match token {
            NativeToken::ETH => self.eth_balance,
            NativeToken::USDC => self.usdc_balance,
            NativeToken::USDT => self.usdt_balance,
        }
    }

    pub fn add_balance(&mut self, token: NativeToken, amount: u128) {
        match token {
            NativeToken::ETH => self.eth_balance = self.eth_balance.saturating_add(amount),
            NativeToken::USDC => self.usdc_balance = self.usdc_balance.saturating_add(amount),
            NativeToken::USDT => self.usdt_balance = self.usdt_balance.saturating_add(amount),
        }
    }

    pub fn sub_balance(&mut self, token: NativeToken, amount: u128) -> Result<(), ()> {
        let bal = self.balance(token);
        if bal < amount {
            return Err(());
        }
        match token {
            NativeToken::ETH => self.eth_balance -= amount,
            NativeToken::USDC => self.usdc_balance -= amount,
            NativeToken::USDT => self.usdt_balance -= amount,
        }
        Ok(())
    }

    pub fn is_contract(&self) -> bool {
        self.code_hash != [0u8; 32]
    }
}

/// State database: thin wrapper over the storage layer for account operations.
pub struct StateDb<'a> {
    db: &'a Database,
}

impl<'a> StateDb<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    pub fn get_account(&self, address: &[u8; 20]) -> Result<AccountState, StorageError> {
        match self.db.get(columns::CF_ACCOUNTS, address)? {
            Some(data) => borsh::from_slice(&data)
                .map_err(|e| StorageError::Serialization(e.to_string())),
            None => Ok(AccountState::default()),
        }
    }

    pub fn put_account(
        &self,
        address: &[u8; 20],
        account: &AccountState,
    ) -> Result<(), StorageError> {
        let data = borsh::to_vec(account)
            .map_err(|e| StorageError::Serialization(e.to_string()))?;
        self.db.put(columns::CF_ACCOUNTS, address, &data)
    }

    pub fn get_code(&self, code_hash: &[u8; 32]) -> Result<Option<Vec<u8>>, StorageError> {
        self.db.get(columns::CF_CODE, code_hash)
    }

    pub fn put_code(&self, code_hash: &[u8; 32], code: &[u8]) -> Result<(), StorageError> {
        self.db.put(columns::CF_CODE, code_hash, code)
    }

    pub fn get_storage(
        &self,
        address: &[u8; 20],
        slot: &[u8; 32],
    ) -> Result<Option<Vec<u8>>, StorageError> {
        let mut key = Vec::with_capacity(52);
        key.extend_from_slice(address);
        key.extend_from_slice(slot);
        self.db.get(columns::CF_EVM_STORAGE, &key)
    }

    pub fn put_storage(
        &self,
        address: &[u8; 20],
        slot: &[u8; 32],
        value: &[u8],
    ) -> Result<(), StorageError> {
        let mut key = Vec::with_capacity(52);
        key.extend_from_slice(address);
        key.extend_from_slice(slot);
        self.db.put(columns::CF_EVM_STORAGE, &key, value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_account_balance_ops() {
        let mut account = AccountState::default();
        account.add_balance(NativeToken::USDC, 1_000_000);
        assert_eq!(account.balance(NativeToken::USDC), 1_000_000);

        account.sub_balance(NativeToken::USDC, 500_000).unwrap();
        assert_eq!(account.balance(NativeToken::USDC), 500_000);

        assert!(account.sub_balance(NativeToken::USDC, 999_999).is_err());
    }
}
