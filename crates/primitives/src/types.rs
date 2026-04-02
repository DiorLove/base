use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};

/// Unique identifier for an escrow instance.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, BorshSerialize, BorshDeserialize,
)]
pub struct EscrowId(pub [u8; 32]);

impl EscrowId {
    pub fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn from_b256(b: alloy_primitives::B256) -> Self {
        Self(b.0)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Unique identifier for a prediction market.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, BorshSerialize, BorshDeserialize,
)]
pub struct MarketId(pub [u8; 32]);

impl MarketId {
    pub fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// Unique identifier for an order in the CLOB.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, BorshSerialize, BorshDeserialize,
)]
pub struct OrderId(pub u64);

impl OrderId {
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}

/// Token types supported natively by the chain.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, BorshSerialize, BorshDeserialize,
)]
pub enum NativeToken {
    ETH,
    USDC,
    USDT,
}

impl NativeToken {
    /// Decimals for the token (USDC/USDT = 6, ETH = 18).
    pub fn decimals(&self) -> u8 {
        match self {
            NativeToken::ETH => 18,
            NativeToken::USDC | NativeToken::USDT => 6,
        }
    }

    /// Human-readable symbol.
    pub fn symbol(&self) -> &'static str {
        match self {
            NativeToken::ETH => "ETH",
            NativeToken::USDC => "USDC",
            NativeToken::USDT => "USDT",
        }
    }
}

/// A balance amount with associated token type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct TokenAmount {
    pub token: NativeToken,
    pub amount: u128,
}

impl TokenAmount {
    pub fn new(token: NativeToken, amount: u128) -> Self {
        Self { token, amount }
    }

    pub fn usdc(amount: u128) -> Self {
        Self::new(NativeToken::USDC, amount)
    }

    pub fn usdt(amount: u128) -> Self {
        Self::new(NativeToken::USDT, amount)
    }

    pub fn eth(amount: u128) -> Self {
        Self::new(NativeToken::ETH, amount)
    }

    pub fn is_zero(&self) -> bool {
        self.amount == 0
    }
}

/// Chain configuration constants.
pub mod chain {
    /// Target block time in milliseconds.
    pub const BLOCK_TIME_MS: u64 = 50;

    /// Batch posting interval in seconds.
    pub const BATCH_INTERVAL_SECS: u64 = 1;

    /// ZK proof generation target time in seconds.
    pub const ZK_PROOF_TARGET_SECS: u64 = 900; // 15 minutes

    /// Chain ID for PredX mainnet.
    pub const CHAIN_ID: u64 = 0x505258; // "PRX" in hex

    /// Chain ID for PredX testnet.
    pub const TESTNET_CHAIN_ID: u64 = 0x505259;

    /// Maximum transactions per block.
    pub const MAX_TXS_PER_BLOCK: usize = 10_000;

    /// Daily gasless stablecoin transfer limit per account (in token units, 6 decimals).
    pub const DAILY_GASLESS_LIMIT: u128 = 10_000_000_000; // 10,000 USDC/USDT
}

/// Timestamp in milliseconds since Unix epoch.
pub type Timestamp = u64;

/// Block number.
pub type BlockNumber = u64;

/// Nonce for transaction ordering.
pub type Nonce = u64;
