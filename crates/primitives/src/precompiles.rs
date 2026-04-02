/// Precompile addresses for PredX native operations.
/// These are callable as regular contract calls from EVM context.

// --- Escrow precompiles (0x70 - 0x7F) ---
pub const PRECOMPILE_CREATE_ESCROW: u64 = 0x70;
pub const PRECOMPILE_DEPOSIT_ESCROW: u64 = 0x71;
pub const PRECOMPILE_APPROVE_ESCROW: u64 = 0x72;
pub const PRECOMPILE_DISPUTE_ESCROW: u64 = 0x73;
pub const PRECOMPILE_RELEASE_ESCROW: u64 = 0x74;
pub const PRECOMPILE_GET_ESCROW: u64 = 0x75;

// --- Market precompiles (0x80 - 0x8F) ---
pub const PRECOMPILE_CREATE_MARKET: u64 = 0x80;
pub const PRECOMPILE_PLACE_ORDER: u64 = 0x81;
pub const PRECOMPILE_CANCEL_ORDER: u64 = 0x82;
pub const PRECOMPILE_RESOLVE_MARKET: u64 = 0x83;
pub const PRECOMPILE_CLAIM_WINNINGS: u64 = 0x84;
pub const PRECOMPILE_GET_ORDERBOOK: u64 = 0x85;
pub const PRECOMPILE_GET_POSITION: u64 = 0x86;

// --- Stablecoin precompiles (0x90 - 0x9F) ---
pub const PRECOMPILE_NATIVE_TRANSFER: u64 = 0x90;
pub const PRECOMPILE_GAS_PRICE_FEED: u64 = 0x91;

/// Check if an address is a PredX precompile.
pub fn is_predx_precompile(addr: u64) -> bool {
    matches!(addr, 0x70..=0x75 | 0x80..=0x86 | 0x90..=0x91)
}
