use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub network: NetworkConfig,
    pub consensus: ConsensusConfig,
    pub mining: MiningConfig,
    pub storage: StorageConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub listen_address: String,
    pub max_peers: usize,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            listen_address: "127.0.0.1:16111".to_string(),
            max_peers: 128,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusConfig {
    pub target_block_time: u64, // in seconds
    pub max_block_mass: u64,
    pub ghostdag_k: u64,
    pub pruning_depth: u64,
    pub finality_depth: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiningConfig {
    pub target_difficulty: u64,
    pub reward_per_block: u64,
    pub halving_interval: u64, // in blocks
}

impl Default for MiningConfig {
    fn default() -> Self {
        Self {
            target_difficulty: 1,
            reward_per_block: 500,
            halving_interval: 1_262_304,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
    pub cache_size: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            network: NetworkConfig {
                listen_address: "127.0.0.1:16111".to_string(),
                max_peers: 128,
            },
            consensus: ConsensusConfig {
                target_block_time: 1,    // 1 second like Kaspa
                max_block_mass: 500_000, // 500KB
                ghostdag_k: 18,          // Kaspa's k parameter
                pruning_depth: 18_432,   // ~2 days at 1s blocks
                finality_depth: 100,
            },
            mining: MiningConfig {
                target_difficulty: 1,
                reward_per_block: 500,       // Initial reward
                halving_interval: 1_262_304, // ~4 years at 1s blocks
            },
            storage: StorageConfig {
                cache_size: 1024 * 1024 * 1024, // 1GB default
            },
        }
    }
}
