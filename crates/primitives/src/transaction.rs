use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};

use crate::types::{NativeToken, Nonce, Timestamp};

/// Gas token selector in the transaction header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum GasToken {
    Native(NativeToken),
    /// Gasless transaction (within daily limit).
    Gasless,
}

/// PredX transaction envelope — extends standard EVM transactions
/// with gas token selection and native operation support.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct PredXTransaction {
    /// Chain ID.
    pub chain_id: u64,
    /// Sender nonce.
    pub nonce: Nonce,
    /// Gas token to pay fees with.
    pub gas_token: GasToken,
    /// Max gas units.
    pub gas_limit: u64,
    /// Max fee per gas (in gas_token units).
    pub max_fee_per_gas: u128,
    /// Max priority fee per gas.
    pub max_priority_fee: u128,
    /// Recipient address. None for contract creation.
    pub to: Option<[u8; 20]>,
    /// Value to transfer (in gas_token's native unit).
    pub value: u128,
    /// Calldata.
    pub data: Vec<u8>,
    /// ECDSA signature v.
    pub v: u64,
    /// ECDSA signature r.
    pub r: [u8; 32],
    /// ECDSA signature s.
    pub s: [u8; 32],
}

/// Transaction receipt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransactionReceipt {
    pub tx_hash: [u8; 32],
    pub block_number: u64,
    pub tx_index: u32,
    pub success: bool,
    pub gas_used: u64,
    pub gas_token: GasToken,
    pub gas_cost: u128,
    pub logs: Vec<LogEntry>,
    /// Instant confirmation timestamp (sequencer promise).
    pub instant_confirmed_at: Timestamp,
    /// Block inclusion timestamp.
    pub block_confirmed_at: Option<Timestamp>,
}

/// A log entry emitted during transaction execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry {
    pub address: [u8; 20],
    pub topics: Vec<[u8; 32]>,
    pub data: Vec<u8>,
}
