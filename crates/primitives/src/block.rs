use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};

use crate::types::{BlockNumber, Timestamp};

/// Block header.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct BlockHeader {
    /// Block number.
    pub number: BlockNumber,
    /// Parent block hash.
    pub parent_hash: [u8; 32],
    /// State root after executing all transactions.
    pub state_root: [u8; 32],
    /// Transactions root (Merkle root of tx hashes).
    pub transactions_root: [u8; 32],
    /// Receipts root.
    pub receipts_root: [u8; 32],
    /// Escrow state root (separate trie for escrow data).
    pub escrow_root: [u8; 32],
    /// Market state root (separate trie for market/orderbook data).
    pub market_root: [u8; 32],
    /// Block timestamp in milliseconds.
    pub timestamp: Timestamp,
    /// Sequencer address.
    pub sequencer: [u8; 20],
    /// Number of transactions in this block.
    pub tx_count: u32,
    /// Gas used in this block.
    pub gas_used: u64,
    /// Extra data (for sequencer versioning, etc.).
    pub extra_data: Vec<u8>,
}

impl BlockHeader {
    /// Compute the block hash (keccak256 of RLP-encoded header).
    pub fn hash(&self) -> [u8; 32] {
        use sha3::{Digest, Keccak256};
        let encoded = borsh::to_vec(self).expect("header serialization should not fail");
        let result = Keccak256::digest(&encoded);
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&result);
        hash
    }
}

/// A full block with header and transaction hashes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub header: BlockHeader,
    /// Transaction hashes included in this block.
    pub tx_hashes: Vec<[u8; 32]>,
}

/// Batch of blocks posted to L1/DA layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Batch {
    /// Batch index.
    pub index: u64,
    /// First block number in this batch.
    pub first_block: BlockNumber,
    /// Last block number in this batch.
    pub last_block: BlockNumber,
    /// State root after the last block.
    pub post_state_root: [u8; 32],
    /// Compressed transaction data.
    pub data: Vec<u8>,
    /// ZK proof (populated after proving).
    pub proof: Option<Vec<u8>>,
}
