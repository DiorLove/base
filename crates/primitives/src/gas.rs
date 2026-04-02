use serde::{Deserialize, Serialize};

use crate::types::NativeToken;

/// Gas price feed: exchange rates between gas tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GasPriceFeed {
    /// ETH price in USD (6 decimal fixed point, e.g., 3_000_000_000 = $3,000).
    pub eth_usd: u64,
    /// Base fee in wei-equivalent units.
    pub base_fee: u64,
    /// Last update timestamp.
    pub updated_at: u64,
}

impl GasPriceFeed {
    /// Convert gas cost from ETH to the specified token.
    pub fn convert_gas_cost(&self, gas_used: u64, token: NativeToken) -> u128 {
        let eth_cost = gas_used as u128 * self.base_fee as u128;
        match token {
            NativeToken::ETH => eth_cost,
            NativeToken::USDC | NativeToken::USDT => {
                // Convert from wei (18 decimals) to USD stablecoin (6 decimals)
                // eth_cost (wei) * eth_usd (6 dec) / 1e18
                eth_cost * self.eth_usd as u128 / 1_000_000_000_000_000_000
            }
        }
    }
}

/// Fee structure for different transaction types.
pub struct FeeSchedule;

impl FeeSchedule {
    /// Escrow creation: free.
    pub const ESCROW_CREATE_FEE_BPS: u32 = 0;

    /// Escrow release: 0.01% (1 basis point).
    pub const ESCROW_RELEASE_FEE_BPS: u32 = 1;

    /// Dispute arbitration: 0.5-1% of disputed amount (50-100 bps).
    pub const DISPUTE_FEE_MIN_BPS: u32 = 50;
    pub const DISPUTE_FEE_MAX_BPS: u32 = 100;

    /// Prediction market trade fee: 0.01-0.05% (1-5 bps).
    pub const MARKET_TRADE_FEE_MIN_BPS: u32 = 1;
    pub const MARKET_TRADE_FEE_MAX_BPS: u32 = 5;

    /// Calculate fee amount from basis points.
    pub fn calculate_fee(amount: u128, fee_bps: u32) -> u128 {
        amount * fee_bps as u128 / 10_000
    }
}
