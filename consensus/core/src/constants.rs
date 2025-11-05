use jio_math::Uint256;

// Network constants
pub const NETWORK_ID: &str = "jio-mainnet";
pub const GENESIS_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000"; // Placeholder

// Supply constants
pub const MAX_SUPPLY: u64 = 21_000_000_000; // 21 billion JIO
pub const INITIAL_REWARD: u64 = 500; // JIO per block
pub const HALVING_INTERVAL: u64 = 1_262_304; // Blocks per halving (~4 years at 1s blocks)

// Consensus constants
pub const GHOSTDAG_K: u64 = 18;
pub const TARGET_BLOCK_TIME: u64 = 1; // seconds
pub const MAX_BLOCK_MASS: u64 = 500_000; // bytes
pub const PRUNING_DEPTH: u64 = 18_432; // ~2 days
pub const FINALITY_DEPTH: u64 = 100;

// Difficulty constants
pub const DIFFICULTY_WINDOW_SIZE: u64 = 144; // ~2.4 minutes
pub const MIN_DIFFICULTY: u64 = 1;
pub const MAX_DIFFICULTY: u64 = u64::MAX;

// PoW constants
pub const HEAVYHASH_MEMORY_SIZE: usize = 1024 * 1024; // 1MB
pub const HEAVYHASH_ITERATIONS: usize = 8192;
