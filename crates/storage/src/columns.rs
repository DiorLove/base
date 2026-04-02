/// Column family names for RocksDB.
/// Each column family stores a different category of data.

/// Account state: address -> { nonce, balances (ETH/USDC/USDT) }
pub const CF_ACCOUNTS: &str = "accounts";

/// EVM storage: (address, slot) -> value
pub const CF_EVM_STORAGE: &str = "evm_storage";

/// Contract code: code_hash -> bytecode
pub const CF_CODE: &str = "code";

/// Block headers: block_number -> BlockHeader
pub const CF_BLOCK_HEADERS: &str = "block_headers";

/// Block bodies: block_number -> list of tx hashes
pub const CF_BLOCK_BODIES: &str = "block_bodies";

/// Transactions: tx_hash -> PredXTransaction
pub const CF_TRANSACTIONS: &str = "transactions";

/// Transaction receipts: tx_hash -> TransactionReceipt
pub const CF_RECEIPTS: &str = "receipts";

/// Escrow state: escrow_id -> Escrow
pub const CF_ESCROWS: &str = "escrows";

/// Dispute state: dispute_id -> Dispute
pub const CF_DISPUTES: &str = "disputes";

/// Market state: market_id -> Market
pub const CF_MARKETS: &str = "markets";

/// Orderbook: (market_id, outcome_index, side, price) -> list of OrderIds
pub const CF_ORDERBOOK: &str = "orderbook";

/// Orders: order_id -> Order
pub const CF_ORDERS: &str = "orders";

/// Positions: (market_id, trader, outcome) -> Position
pub const CF_POSITIONS: &str = "positions";

/// Trie nodes: node_hash -> node_data (for Merkle Patricia Trie)
pub const CF_TRIE_NODES: &str = "trie_nodes";

/// Metadata: key -> value (chain head, latest batch, etc.)
pub const CF_META: &str = "meta";

/// All column families used by PredX.
pub const ALL_COLUMN_FAMILIES: &[&str] = &[
    CF_ACCOUNTS,
    CF_EVM_STORAGE,
    CF_CODE,
    CF_BLOCK_HEADERS,
    CF_BLOCK_BODIES,
    CF_TRANSACTIONS,
    CF_RECEIPTS,
    CF_ESCROWS,
    CF_DISPUTES,
    CF_MARKETS,
    CF_ORDERBOOK,
    CF_ORDERS,
    CF_POSITIONS,
    CF_TRIE_NODES,
    CF_META,
];
