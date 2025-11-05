//! Node configuration management

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Configuration for the Jio full node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeConfig {
    /// Data directory for blockchain data
    pub data_dir: String,
    /// RPC server bind address
    pub rpc_bind_address: String,
    /// P2P server bind address
    pub p2p_bind_address: String,
    /// Maximum number of P2P peers
    pub max_peers: usize,
    /// Enable mining
    pub mining_enabled: bool,
    /// Mining address (for coinbase rewards)
    pub mining_address: String,
    /// Database cache size in MB
    pub db_cache_size_mb: usize,
    /// Maximum block size in bytes
    pub max_block_size: usize,
    /// Target block time in seconds
    pub target_block_time: u64,
    /// Genesis block hash
    pub genesis_hash: String,
}

impl Default for NodeConfig {
    fn default() -> Self {
        Self {
            data_dir: "./data".to_string(),
            rpc_bind_address: "127.0.0.1:8080".to_string(),
            p2p_bind_address: "0.0.0.0:8333".to_string(),
            max_peers: 125,
            mining_enabled: false,
            mining_address: "miner_address_placeholder".to_string(),
            db_cache_size_mb: 1024,
            max_block_size: 1_000_000, // 1MB
            target_block_time: 600,    // 10 minutes
            genesis_hash: "0000000000000000000000000000000000000000000000000000000000000000"
                .to_string(),
        }
    }
}

impl NodeConfig {
    /// Load configuration from a TOML file
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let contents = fs::read_to_string(path)?;
        let config: Self = toml::from_str(&contents)?;
        Ok(config)
    }

    /// Save configuration to a TOML file
    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<(), Box<dyn std::error::Error>> {
        let toml_string = toml::to_string_pretty(self)?;
        fs::write(path, toml_string)?;
        Ok(())
    }

    /// Get the database path
    pub fn database_path(&self) -> String {
        format!("{}/db", self.data_dir)
    }

    /// Get the wallet path
    pub fn wallet_path(&self) -> String {
        format!("{}/wallet", self.data_dir)
    }
}
