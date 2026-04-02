use thiserror::Error;

use crate::types::EscrowId;

#[derive(Error, Debug)]
pub enum PredXError {
    // --- Escrow errors ---
    #[error("escrow not found: {0:?}")]
    EscrowNotFound(EscrowId),

    #[error("escrow already in terminal state")]
    EscrowTerminal,

    #[error("escrow insufficient deposit: need {need}, have {have}")]
    EscrowInsufficientDeposit { need: u128, have: u128 },

    #[error("escrow unauthorized: sender is not a party to this escrow")]
    EscrowUnauthorized,

    #[error("escrow approval already given")]
    EscrowAlreadyApproved,

    #[error("milestone not ready: previous milestone not completed")]
    MilestoneNotReady,

    #[error("escrow timeout not reached")]
    EscrowTimeoutNotReached,

    #[error("escrow already disputed")]
    EscrowAlreadyDisputed,

    // --- Market errors ---
    #[error("market not found")]
    MarketNotFound,

    #[error("market not open for trading")]
    MarketNotOpen,

    #[error("market already resolved")]
    MarketAlreadyResolved,

    #[error("invalid price: must be 1-9999 bps, got {0}")]
    InvalidPrice(u32),

    #[error("invalid outcome index: {index} >= {max}")]
    InvalidOutcome { index: u32, max: u32 },

    #[error("order not found")]
    OrderNotFound,

    #[error("insufficient balance")]
    InsufficientBalance,

    // --- Transaction errors ---
    #[error("invalid nonce: expected {expected}, got {got}")]
    InvalidNonce { expected: u64, got: u64 },

    #[error("gas limit exceeded")]
    GasLimitExceeded,

    #[error("daily gasless limit exceeded")]
    GaslessLimitExceeded,

    #[error("invalid signature")]
    InvalidSignature,

    // --- State errors ---
    #[error("state root mismatch")]
    StateRootMismatch,

    #[error("storage error: {0}")]
    Storage(String),

    // --- General ---
    #[error("invalid argument: {0}")]
    InvalidArgument(String),

    #[error("internal error: {0}")]
    Internal(String),
}
