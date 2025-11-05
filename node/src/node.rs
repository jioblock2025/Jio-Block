//! Core node implementation

use crate::config::NodeConfig;
use crate::rpc::RpcServer;
use jio_consensus::ConsensusManager;
use jio_consensus_core::{
    config::{ConsensusConfig, StorageConfig},
    Config, ConsensusApi,
};
use jio_database::Database;
use jio_mining::manager::MiningManager;
use jio_p2p::Hub;
use jio_wallet::Wallet;
use log::{error, info};
use parking_lot::RwLock;
use std::sync::Arc;
use tokio::sync::RwLock as AsyncRwLock;

/// Full node implementation orchestrating all blockchain components
pub struct Node {
    config: NodeConfig,
    consensus: Arc<AsyncRwLock<Arc<ConsensusManager>>>,
    mining_manager: Arc<RwLock<Option<Arc<MiningManager>>>>,
    p2p_hub: Arc<Hub>,
    database: Arc<Database>,
    wallet: Arc<RwLock<Wallet<Arc<ConsensusManager>>>>,
    rpc_server: Option<RpcServer>,
    // Bind address derived from consensus core network config
    p2p_bind_from_consensus: String,
}

impl Node {
    /// Create a new node instance
    pub async fn new(config: NodeConfig) -> Result<Self, Box<dyn std::error::Error>> {
        info!("Initializing Jio node...");

        // Ensure data directory exists
        std::fs::create_dir_all(&config.data_dir)?;

        // Initialize database
        let database = Arc::new(Database::open(&config.database_path())?);

        // Initialize consensus configuration
        let consensus_config = Config {
            network: Default::default(),
            consensus: ConsensusConfig {
                target_block_time: config.target_block_time,
                max_block_mass: config.max_block_size as u64,
                ghostdag_k: 18,
                finality_depth: 100,
                pruning_depth: 1000,
            },
            mining: Default::default(),
            storage: StorageConfig {
                cache_size: config.db_cache_size_mb * 1024 * 1024,
            },
        };

        // Initialize P2P hub
        // Use consensus core network defaults for P2P sizing
        let (p2p_hub, _event_receiver) = Hub::new(consensus_config.network.max_peers);
        let p2p_hub = Arc::new(p2p_hub);

        // Initialize consensus manager
        let consensus_manager = Arc::new(ConsensusManager::new(
            consensus_config,
            database.clone(),
            p2p_hub.clone(),
        ));
        let consensus = Arc::new(AsyncRwLock::new(consensus_manager.clone()));

        // Initialize wallet
        let wallet = Arc::new(RwLock::new(Wallet::new(consensus.clone())));

        // Initialize mining manager (if mining is enabled)
        let mining_manager = if config.mining_enabled {
            Some(Arc::new(MiningManager::new(
                consensus_manager.clone() as Arc<dyn ConsensusApi + Send + Sync>
            )))
        } else {
            None
        };

        let node = Self {
            config,
            consensus,
            mining_manager: Arc::new(RwLock::new(mining_manager)),
            p2p_hub,
            database,
            wallet,
            rpc_server: None,
            p2p_bind_from_consensus: consensus_config.network.listen_address.clone(),
        };

        info!("Node initialized successfully");
        Ok(node)
    }

    /// Start the node and all its components
    pub async fn start(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Starting node components...");

        // Start P2P networking
        let p2p_bind = self.p2p_bind_from_consensus.clone();
        let p2p_hub = self.p2p_hub.clone();
        tokio::spawn(async move {
            if let Err(e) = p2p_hub.run(&p2p_bind).await {
                error!("P2P hub error: {}", e);
            }
        });

        // Start mining if enabled
        let maybe_manager = {
            let guard = self.mining_manager.read();
            guard.as_ref().cloned()
        };
        if let Some(manager) = maybe_manager {
            info!("Starting mining...");
            manager.start_mining().await?;
        }

        // Start RPC server
        let rpc_server = RpcServer::new(
            self.consensus.clone(),
            self.mining_manager.clone(),
            self.wallet.clone(),
            self.config.rpc_bind_address.clone(),
        );
        let rpc_server = rpc_server.start().await?;
        self.rpc_server = Some(rpc_server);

        info!("Node started successfully");
        Ok(())
    }

    /// Stop the node and all its components
    pub async fn stop(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Stopping node components...");

        // Stop RPC server
        if let Some(rpc_server) = self.rpc_server.take() {
            rpc_server.stop().await?;
        }

        // Stop mining
        let maybe_manager = {
            let guard = self.mining_manager.read();
            guard.as_ref().cloned()
        };
        if let Some(manager) = maybe_manager {
            info!("Stopping mining...");
            manager.stop_mining().await?;
        }

        // Database and P2P hub will be automatically closed when dropped

        info!("Node stopped successfully");
        Ok(())
    }

    /// Get the RPC bind address
    pub fn rpc_bind_address(&self) -> &str {
        &self.config.rpc_bind_address
    }

    /// Get the P2P bind address
    pub fn p2p_bind_address(&self) -> &str {
        &self.p2p_bind_from_consensus
    }

    /// Get consensus API
    pub fn consensus(&self) -> Arc<AsyncRwLock<Arc<ConsensusManager>>> {
        self.consensus.clone()
    }

    /// Get mining manager (if available)
    pub fn mining_manager(&self) -> Arc<RwLock<Option<Arc<MiningManager>>>> {
        self.mining_manager.clone()
    }

    /// Get wallet
    pub fn wallet(&self) -> Arc<RwLock<Wallet<Arc<ConsensusManager>>>> {
        self.wallet.clone()
    }

    /// Get database
    pub fn database(&self) -> Arc<Database> {
        self.database.clone()
    }

    /// Get P2P hub
    pub fn p2p_hub(&self) -> Arc<Hub> {
        self.p2p_hub.clone()
    }
}
