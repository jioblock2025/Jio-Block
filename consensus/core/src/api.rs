use crate::Config;
use jio_database::Database;
use jio_p2p::Hub;
use std::sync::Arc;

#[async_trait::async_trait]
pub trait ConsensusApi: Send + Sync {
    fn get_config(&self) -> &Config;
    fn get_database(&self) -> &Database;
    fn get_p2p_hub(&self) -> &Hub;
    async fn validate_block(&self, block_data: &[u8]) -> Result<(), ConsensusError>;
    fn get_current_difficulty(&self) -> u64;
    fn get_block_reward(&self, block_height: u64) -> u64;
    async fn get_block_template(&self) -> Result<Vec<u8>, ConsensusError>;
    async fn submit_block(&self, block_data: &[u8]) -> Result<(), ConsensusError>;
    async fn submit_transaction(&self, tx_data: &[u8]) -> Result<(), ConsensusError>;
    async fn broadcast_block(&self, block_hash: &jio_hashes::Hash) -> Result<(), ConsensusError>;
    async fn request_blocks(&self, hashes: &[jio_hashes::Hash]) -> Result<(), ConsensusError>;
    
    // Mempool API
    async fn get_mempool_size(&self) -> usize;
    async fn get_mempool_mass(&self) -> u64;
    async fn get_mempool_transaction(&self, txid: &jio_hashes::Hash) -> Option<Vec<u8>>;
}

// Allow using Arc-wrapped consensus implementors transparently as a ConsensusApi
#[async_trait::async_trait]
impl<T: ConsensusApi + ?Sized> ConsensusApi for Arc<T> {
    fn get_config(&self) -> &Config {
        self.as_ref().get_config()
    }

    fn get_database(&self) -> &Database {
        self.as_ref().get_database()
    }

    fn get_p2p_hub(&self) -> &Hub {
        self.as_ref().get_p2p_hub()
    }

    async fn validate_block(&self, block_data: &[u8]) -> Result<(), ConsensusError> {
        self.as_ref().validate_block(block_data).await
    }

    fn get_current_difficulty(&self) -> u64 {
        self.as_ref().get_current_difficulty()
    }

    fn get_block_reward(&self, block_height: u64) -> u64 {
        self.as_ref().get_block_reward(block_height)
    }

    async fn get_block_template(&self) -> Result<Vec<u8>, ConsensusError> {
        self.as_ref().get_block_template().await
    }

    async fn submit_block(&self, block_data: &[u8]) -> Result<(), ConsensusError> {
        self.as_ref().submit_block(block_data).await
    }

    async fn submit_transaction(&self, tx_data: &[u8]) -> Result<(), ConsensusError> {
        self.as_ref().submit_transaction(tx_data).await
    }

    async fn broadcast_block(&self, block_hash: &jio_hashes::Hash) -> Result<(), ConsensusError> {
        self.as_ref().broadcast_block(block_hash).await
    }

    async fn request_blocks(&self, hashes: &[jio_hashes::Hash]) -> Result<(), ConsensusError> {
        self.as_ref().request_blocks(hashes).await
    }

    async fn get_mempool_size(&self) -> usize {
        self.as_ref().get_mempool_size().await
    }

    async fn get_mempool_mass(&self) -> u64 {
        self.as_ref().get_mempool_mass().await
    }

    async fn get_mempool_transaction(&self, txid: &jio_hashes::Hash) -> Option<Vec<u8>> {
        self.as_ref().get_mempool_transaction(txid).await
    }
}

#[derive(Debug, Clone)]
pub enum ConsensusError {
    InvalidBlock(String),
    InvalidTransaction(String),
    InsufficientWork(String),
    OrphanBlock(String),
}

impl std::fmt::Display for ConsensusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConsensusError::InvalidBlock(msg) => write!(f, "Invalid block: {}", msg),
            ConsensusError::InvalidTransaction(msg) => write!(f, "Invalid transaction: {}", msg),
            ConsensusError::InsufficientWork(msg) => write!(f, "Insufficient work: {}", msg),
            ConsensusError::OrphanBlock(msg) => write!(f, "Orphan block: {}", msg),
        }
    }
}

impl std::error::Error for ConsensusError {}
