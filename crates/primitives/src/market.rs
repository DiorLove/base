use borsh::{BorshDeserialize, BorshSerialize};
use serde::{Deserialize, Serialize};

use crate::types::{EscrowId, MarketId, NativeToken, OrderId, Timestamp};

/// Type of prediction market.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum MarketType {
    /// Yes/No outcome (e.g., "Will BTC hit $200K by 2026?").
    Binary,
    /// Numeric range outcome (e.g., "BTC price at year end", range $50K-$300K).
    Scalar { min_value: u128, max_value: u128 },
    /// Multiple choice (e.g., "Next US president?").
    Categorical { num_outcomes: u32 },
}

/// Current state of a market.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum MarketStatus {
    /// Accepting orders.
    Open,
    /// Trading halted, awaiting resolution.
    Closed,
    /// Outcome determined, escrow releasing.
    Resolved { outcome: MarketOutcome },
    /// Under dispute.
    Disputed,
}

/// Resolved outcome of a market.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum MarketOutcome {
    /// Binary: true = Yes, false = No.
    Binary(bool),
    /// Scalar: the resolved value.
    Scalar(u128),
    /// Categorical: index of the winning outcome.
    Categorical(u32),
    /// Market voided (invalid question, oracle failure, etc.).
    Voided,
}

/// Full market state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Market {
    pub id: MarketId,
    pub market_type: MarketType,
    pub creator: [u8; 20],
    pub title_hash: [u8; 32],
    pub description_hash: [u8; 32],
    pub escrow_id: EscrowId,
    pub collateral_token: NativeToken,
    pub total_volume: u128,
    pub status: MarketStatus,
    pub created_at: Timestamp,
    pub close_time: Timestamp,
    pub resolution_time: Option<Timestamp>,
    /// Oracle addresses for resolution.
    pub oracles: Vec<[u8; 20]>,
}

/// Side of an order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum OrderSide {
    Buy,
    Sell,
}

/// Order type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub enum OrderType {
    Limit,
    Market,
}

/// An order in the CLOB.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Order {
    pub id: OrderId,
    pub market_id: MarketId,
    pub trader: [u8; 20],
    pub side: OrderSide,
    pub order_type: OrderType,
    /// Outcome index (0 = Yes/first, 1 = No/second, etc.).
    pub outcome_index: u32,
    /// Price in basis points (0-10000, where 10000 = 100%).
    pub price_bps: u32,
    /// Amount in collateral token units.
    pub amount: u128,
    /// Remaining unfilled amount.
    pub remaining: u128,
    pub created_at: Timestamp,
}

impl Order {
    pub fn is_filled(&self) -> bool {
        self.remaining == 0
    }
}

/// A trade (fill) resulting from order matching.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Trade {
    pub market_id: MarketId,
    pub buy_order_id: OrderId,
    pub sell_order_id: OrderId,
    pub price_bps: u32,
    pub amount: u128,
    pub timestamp: Timestamp,
}

/// A position held by a trader in a market.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, BorshSerialize, BorshDeserialize)]
pub struct Position {
    pub market_id: MarketId,
    pub trader: [u8; 20],
    pub outcome_index: u32,
    /// Number of outcome shares held.
    pub shares: u128,
    /// Average entry price in basis points.
    pub avg_price_bps: u32,
}
