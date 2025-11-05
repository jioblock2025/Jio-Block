use crate::mempool::mempool::TransactionPool;
use crate::monitor::MiningMonitor;
use jio_consensus_core::{ConsensusApi, ConsensusError};
use jio_hashes::pow::heavy_hash;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

pub struct MiningManager {
    consensus: Arc<dyn ConsensusApi>,
    transaction_pool: Arc<Mutex<TransactionPool>>,
    monitor: Arc<MiningMonitor>,
    mining_task: Arc<Mutex<Option<JoinHandle<()>>>>,
    is_mining: Arc<Mutex<bool>>,
}

impl MiningManager {
    pub fn new(consensus: Arc<dyn ConsensusApi>) -> Self {
        Self {
            consensus,
            transaction_pool: Arc::new(Mutex::new(TransactionPool::new())),
            monitor: Arc::new(MiningMonitor::new()),
            mining_task: Arc::new(Mutex::new(None)),
            is_mining: Arc::new(Mutex::new(false)),
        }
    }

    pub async fn start_mining(&self) -> Result<(), MiningError> {
        let mut is_mining = self.is_mining.lock().await;
        if *is_mining {
            return Err(MiningError::AlreadyMining);
        }
        *is_mining = true;
        self.monitor.set_mining_status(true).await;
        drop(is_mining);

        let consensus = self.consensus.clone();
        let transaction_pool = self.transaction_pool.clone();
        let monitor = self.monitor.clone();
        let is_mining = self.is_mining.clone();

        let mut task_lock = self.mining_task.lock().await;
        *task_lock = Some(tokio::spawn(async move {
            loop {
                let mining_active = *is_mining.lock().await;
                if !mining_active {
                    break;
                }

                // Fetch block template
                let template = match consensus.get_block_template().await {
                    Ok(t) => t,
                    Err(e) => {
                        eprintln!("Failed to get block template: {}", e);
                        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                        continue;
                    }
                };

                // Get transactions from pool
                let transactions = transaction_pool.lock().await.get_transactions_for_block();

                // Mine the block
                if let Some(block_data) = Self::mine_block(&template, &transactions, &monitor).await
                {
                    // Submit the block
                    if let Err(e) = consensus.submit_block(&block_data).await {
                        eprintln!("Failed to submit block: {}", e);
                    } else {
                        monitor.record_block_found().await;
                    }
                }

                // Small delay to prevent tight loop
                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
            }
        }));

        Ok(())
    }

    pub async fn stop_mining(&self) -> Result<(), MiningError> {
        let mut is_mining = self.is_mining.lock().await;
        if !*is_mining {
            return Err(MiningError::NotMining);
        }
        *is_mining = false;
        self.monitor.set_mining_status(false).await;
        drop(is_mining);

        if let Some(task) = self.mining_task.lock().await.take() {
            task.abort();
        }

        Ok(())
    }

    async fn mine_block(
        template: &[u8],
        transactions: &[Vec<u8>],
        monitor: &MiningMonitor,
    ) -> Option<Vec<u8>> {
        let mut nonce = 0u64;
        let target = 0x0000FFFF_FFFFFFFF_FFFFFFFF_FFFFFFFF_u128; // Simplified target

        loop {
            let mut block_data = template.to_vec();
            block_data.extend_from_slice(&nonce.to_le_bytes());

            // Add transactions
            for tx in transactions {
                block_data.extend(tx);
            }

            let hash = heavy_hash(&block_data);
            let hash_value = u128::from_be_bytes(hash.to_bytes()[0..16].try_into().unwrap());

            monitor.record_hash_attempt().await;

            if hash_value < target {
                return Some(block_data);
            }

            nonce += 1;

            // Prevent infinite loop in demo
            if nonce > 1_000_000 {
                break;
            }
        }

        None
    }

    pub async fn add_transaction(&self, tx_data: Vec<u8>) -> Result<(), MiningError> {
        self.transaction_pool
            .lock()
            .await
            .add_transaction(tx_data)
            .map_err(|_| {
                MiningError::ConsensusError(ConsensusError::InvalidBlock(
                    "Transaction pool error".to_string(),
                ))
            })?;
        Ok(())
    }

    pub async fn get_stats(&self) -> crate::monitor::MiningStats {
        self.monitor.get_stats().await
    }
}

#[derive(Debug)]
pub enum MiningError {
    AlreadyMining,
    NotMining,
    ConsensusError(ConsensusError),
}

impl std::fmt::Display for MiningError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MiningError::AlreadyMining => write!(f, "Mining is already active"),
            MiningError::NotMining => write!(f, "Mining is not active"),
            MiningError::ConsensusError(e) => write!(f, "Consensus error: {}", e),
        }
    }
}

impl std::error::Error for MiningError {}
