use crate::pipeline::Pipeline;
use crate::processes::{
    CoinbaseManager, GhostdagManager, MassCalculator, Mempool, MerkleTreeBuilder, PruningManager,
    ReachabilityManager, TransactionValidator, UtxoManager,
};
use jio_consensus_core::{Config, ConsensusApi, ConsensusError};
use jio_consensus_model::{Block, BlockHeader, Outpoint, Transaction, UtxoEntry};
use jio_database::Database;
use jio_hashes::Hash;
use jio_math::Uint256;
use jio_p2p::{flows::request_blocks::BlocksFlow, Hub};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct ConsensusManager {
    config: Config,
    database: Arc<Database>,
    p2p_hub: Arc<Hub>,
    blocks: Arc<RwLock<HashMap<Hash, Arc<Block>>>>,
    headers: Arc<RwLock<HashMap<Hash, Arc<BlockHeader>>>>,
    tips: Arc<RwLock<Vec<Hash>>>,
    total_work: Arc<RwLock<Uint256>>,
    difficulty: Arc<RwLock<Uint256>>,
    pipeline: Pipeline,
    coinbase_manager: CoinbaseManager, // difficulty_manager: DifficultyManager,
    ghostdag_manager: GhostdagManager,
    reachability_manager: ReachabilityManager,
    pub transaction_validator: TransactionValidator,
    mass_calculator: MassCalculator,
    pruning_manager: PruningManager,
    merkle_builder: RwLock<MerkleTreeBuilder>,
    utxo_manager: RwLock<UtxoManager>,
    mempool: RwLock<Mempool>,
}

impl ConsensusManager {
    async fn validate_block_template(&self, block: &Block) -> Result<(), ConsensusError> {
        // Basic validation of block template before returning it
        if block.transactions.is_empty() {
            return Err(ConsensusError::InvalidBlock(
                "Block template must have at least one transaction (coinbase)".to_string(),
            ));
        }

        // Check that first transaction is coinbase
        if !block.transactions[0].is_coinbase() {
            return Err(ConsensusError::InvalidBlock(
                "First transaction must be coinbase".to_string(),
            ));
        }

        // Validate parents exist
        for parent in &block.header.parents {
            let guard = self.blocks.read().await;
            if !guard.contains_key(parent) {
                return Err(ConsensusError::InvalidBlock(format!(
                    "Parent block {} not found",
                    parent
                )));
            }
        }

        // Basic header validation
        if block.header.version != 1 {
            return Err(ConsensusError::InvalidBlock(
                "Invalid block version".to_string(),
            ));
        }

        if block.header.timestamp == 0 {
            return Err(ConsensusError::InvalidBlock(
                "Invalid block timestamp".to_string(),
            ));
        }

        Ok(())
    }

    pub fn new(config: Config, database: Arc<Database>, p2p_hub: Arc<Hub>) -> Self {
        let pipeline = Pipeline::new(&config);
        let coinbase_manager = CoinbaseManager::new();
        // let difficulty_manager = DifficultyManager::new(144, config.consensus.target_block_time);
        let ghostdag_manager = GhostdagManager::new();
        let reachability_manager = ReachabilityManager::new();
        let transaction_validator = TransactionValidator::new();
        let mass_calculator = MassCalculator::new(1, 1, 100, 100_000, 500_000);
        let pruning_manager = PruningManager::new(
            config.consensus.finality_depth,
            config.consensus.pruning_depth,
        );

        Self {
            config,
            database,
            p2p_hub,
            blocks: Arc::new(RwLock::new(HashMap::new())),
            headers: Arc::new(RwLock::new(HashMap::new())),
            tips: Arc::new(RwLock::new(Vec::new())),
            total_work: Arc::new(RwLock::new(Uint256::zero())),
            difficulty: Arc::new(RwLock::new(Uint256::from_u64(1))),
            pipeline,
            coinbase_manager, // difficulty_manager,
            ghostdag_manager,
            reachability_manager,
            transaction_validator,
            mass_calculator,
            pruning_manager,
            merkle_builder: RwLock::new(MerkleTreeBuilder::new()),
            utxo_manager: RwLock::new(UtxoManager::new()),
            mempool: RwLock::new(Mempool::new(50000, 500_000)),
        }
    }

    pub async fn add_block(&mut self, block: Block) -> Result<(), ConsensusError> {
        let block_arc = Arc::new(block);
        let block_hash = block_arc.hash();

        // Validate the block through the pipeline
        self.pipeline.validate_block(&block_arc, self).await?;

        // Store the block and header
        self.blocks
            .write()
            .await
            .insert(block_hash.clone(), block_arc.clone());
        self.headers
            .write()
            .await
            .insert(block_hash.clone(), Arc::new(block_arc.header.clone()));

        // Metrics: block accepted (metrics disabled in this build)

        // Update total work
        let work = self.calculate_work(&block_arc.header)?;
        {
            let mut total_work = self.total_work.write().await;
            *total_work = total_work.clone() + work;
        }

        // Update tips and DAG
        self.update_tips(block_hash.clone()).await;

        // Metrics: tips and fork indicators (metrics disabled in this build)

        // Metrics: finality ETA proxy (metrics disabled in this build)

        // Update managers
        self.ghostdag_manager
            .add_block(block_hash.clone(), block_arc.header.parents.clone())?;
        self.reachability_manager.add_block(
            block_hash.clone(),
            block_arc
                .header
                .parents
                .first()
                .cloned()
                .unwrap_or(Hash::zero()),
        )?;
        self.pruning_manager
            .add_block(block_hash.clone(), &block_arc.header.parents)?;

        Ok(())
    }

    fn calculate_work(&self, header: &BlockHeader) -> Result<Uint256, ConsensusError> {
        // Simplified work calculation - in practice, this would use the difficulty target
        Ok(Uint256::from_u64(header.bits as u64))
    }

    pub fn calculate_transaction_mass(&self, tx: &Transaction) -> u64 {
        self.mass_calculator.calculate_transaction_mass(tx)
    }

    pub fn max_block_mass(&self) -> u64 {
        self.config.consensus.max_block_mass
    }

    pub fn ghostdag_k(&self) -> u64 {
        self.config.consensus.ghostdag_k
    }

    async fn update_tips(&self, new_block: Hash) {
        let mut tips = self.tips.write().await;
        // Simplified tip selection - just add the new block as a tip
        // In full GHOSTDAG, this would be more complex
        if !tips.contains(&new_block) {
            tips.push(new_block);
        }
        // Keep only the most recent tips (simplified)
        while tips.len() > 10 {
            tips.remove(0);
        }
    }

    pub async fn get_block(&self, hash: &Hash) -> Option<Arc<Block>> {
        self.blocks.read().await.get(hash).cloned()
    }

    pub async fn get_header(&self, hash: &Hash) -> Option<Arc<BlockHeader>> {
        self.headers.read().await.get(hash).cloned()
    }

    pub async fn get_tips(&self) -> Vec<Hash> {
        self.tips.read().await.clone()
    }

    pub async fn get_total_work(&self) -> Uint256 {
        self.total_work.read().await.clone()
    }

    pub async fn get_difficulty(&self) -> Uint256 {
        self.difficulty.read().await.clone()
    }

    // UTXO management methods
    pub fn get_utxo(&self, outpoint: &Outpoint) -> Result<Option<UtxoEntry>, ConsensusError> {
        let key = Self::utxo_key(outpoint);
        match self.database.get(&key) {
            Ok(Some(data)) => {
                let utxo = UtxoEntry::from_key_value(&key, &data).map_err(|e| {
                    ConsensusError::InvalidBlock(format!("Failed to deserialize UTXO: {}", e))
                })?;
                Ok(Some(utxo))
            }
            Ok(None) => Ok(None),
            Err(e) => Err(ConsensusError::InvalidBlock(format!(
                "Database error: {}",
                e
            ))),
        }
    }

    pub fn store_utxo(&self, utxo: &UtxoEntry) -> Result<(), ConsensusError> {
        let key = utxo.key();
        let value = bincode::serialize(utxo).map_err(|e| {
            ConsensusError::InvalidBlock(format!("Failed to serialize UTXO: {}", e))
        })?;
        self.database
            .put(&key, &value)
            .map_err(|e| ConsensusError::InvalidBlock(format!("Database error: {}", e)))
    }

    pub fn remove_utxo(&self, outpoint: &Outpoint) -> Result<(), ConsensusError> {
        let key = Self::utxo_key(outpoint);
        self.database
            .delete(&key)
            .map_err(|e| ConsensusError::InvalidBlock(format!("Database error: {}", e)))
    }

    fn utxo_key(outpoint: &Outpoint) -> Vec<u8> {
        let mut key = b"utxo:".to_vec();
        key.extend_from_slice(&outpoint.txid.to_bytes());
        key.extend_from_slice(&outpoint.index.to_le_bytes());
        key
    }

    pub async fn add_block_with_utxo(
        &mut self,
        block: Block,
        block_height: u64,
    ) -> Result<(), ConsensusError> {
        let block_arc = Arc::new(block);
        let block_hash = block_arc.hash();

        // Validate the block through the pipeline
        self.pipeline.validate_block(&block_arc, self).await?;

        // Process UTXO changes
        self.process_utxo_changes(&block_arc, block_height).await?;

        // Store the block and header
        self.blocks
            .write()
            .await
            .insert(block_hash.clone(), block_arc.clone());
        self.headers
            .write()
            .await
            .insert(block_hash.clone(), Arc::new(block_arc.header.clone()));

        // Update total work
        let work = self.calculate_work(&block_arc.header)?;
        {
            let mut total_work = self.total_work.write().await;
            *total_work = total_work.clone() + work;
        }

        // Update tips and DAG
        self.update_tips(block_hash.clone()).await;

        // Update managers
        self.ghostdag_manager
            .add_block(block_hash.clone(), block_arc.header.parents.clone())?;
        self.reachability_manager.add_block(
            block_hash.clone(),
            block_arc
                .header
                .parents
                .first()
                .cloned()
                .unwrap_or(Hash::zero()),
        )?;
        self.pruning_manager
            .add_block(block_hash.clone(), &block_arc.header.parents)?;

        Ok(())
    }

    async fn process_utxo_changes(
        &self,
        block: &Block,
        block_height: u64,
    ) -> Result<(), ConsensusError> {
        // Build atomic batch for all UTXO changes using database's batch API
        let mut batch = jio_database::WriteBatch::default();
        
        // Spend inputs (remove UTXOs)
        for tx in &block.transactions {
            for input in &tx.inputs {
                if !tx.is_coinbase() {
                    let key = Self::utxo_key(&input.previous_outpoint);
                    batch.delete(&key);
                }
            }
        }

        // Add outputs (create new UTXOs)
        for tx in block.transactions.iter() {
            for (output_index, output) in tx.outputs.iter().enumerate() {
                let outpoint = Outpoint {
                    txid: tx.txid(),
                    index: output_index as u32,
                };
                let utxo = UtxoEntry::new(outpoint, output.clone(), block_height, tx.is_coinbase());
                let key = utxo.key();
                let value = bincode::serialize(&utxo).map_err(|e| {
                    ConsensusError::InvalidBlock(format!("Failed to serialize UTXO: {}", e))
                })?;
                batch.put(&key, &value);
            }
        }

        // Execute batch atomically
        self.database.write(batch).map_err(|e| {
            ConsensusError::InvalidBlock(format!("Database batch write failed: {}", e))
        })?;

        Ok(())
    }
}

#[async_trait::async_trait]
impl ConsensusApi for ConsensusManager {
    fn get_config(&self) -> &Config {
        &self.config
    }

    fn get_database(&self) -> &Database {
        &self.database
    }

    fn get_p2p_hub(&self) -> &Hub {
        &self.p2p_hub
    }

    fn get_current_difficulty(&self) -> u64 {
        // Use network-configured target difficulty
        self.config.mining.target_difficulty
    }

    fn get_block_reward(&self, height: u64) -> u64 {
        // Proper block reward calculation with halving every 210,000 blocks
        const INITIAL_REWARD: u64 = 50_0000_0000; // 50 coins in satoshis
        const HALVING_INTERVAL: u64 = 210_000;

        let halvings = height / HALVING_INTERVAL;
        if halvings >= 64 {
            // After 64 halvings reward is 0
            return 0;
        }

        INITIAL_REWARD >> halvings
    }

    async fn validate_block(&self, block_data: &[u8]) -> Result<(), ConsensusError> {
        // Deserialize block from bytes
        let block: Block = bincode::deserialize(block_data)
            .map_err(|e| ConsensusError::InvalidBlock(format!("Deserialization failed: {}", e)))?;
        self.pipeline.validate_block(&Arc::new(block), self).await
    }

    async fn get_block_template(&self) -> Result<Vec<u8>, ConsensusError> {
        // Get current tips
        let tips = self.get_tips().await;

        // Estimate height from tips count (simplified - in practice would track actual height)
        // For now, use block count as proxy for height
        let height = {
            let blocks = self.blocks.read().await;
            blocks.len() as u64
        };
        let _reward = self.get_block_reward(height);
        let coinbase = self
            .coinbase_manager
            .create_coinbase(height, b"miner_address");

        // Select transactions from mempool (limited by mass)
        let mut selected_txs = vec![coinbase];
        let max_block_mass = self.config.consensus.max_block_mass;
        let current_mass = self
            .mass_calculator
            .calculate_transaction_mass(&selected_txs[0]);

        // Select additional transactions from mempool
        {
            let mempool = self.mempool.read().await;
            let available_mass = max_block_mass.saturating_sub(current_mass);
            let additional_txs = mempool.select_transactions(available_mass);
            selected_txs.extend(additional_txs);
        }

        // Calculate merkle root and commitments
        let merkle_root = {
            let mut builder = self.merkle_builder.write().await;
            for tx in &selected_txs {
                builder.add_transaction(tx);
            }
            builder.build()
        };
        let utxo_commitment = {
            let utxo_manager = self.utxo_manager.read().await;
            utxo_manager.calculate_commitment().root_hash
        };

        let block = Block {
            header: BlockHeader {
                version: 1,
                parents: tips,
                hash_merkle_root: merkle_root,
                accepted_id_merkle_root: Hash::zero(), // Simplified
                utxo_commitment,
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as u64,
                bits: self.get_current_difficulty() as u32,
                nonce: 0,
                daa_score: 0,                // Simplified
                blue_work: Uint256::zero(),  // Simplified
                blue_score: 0,               // Simplified
                pruning_point: Hash::zero(), // Simplified
            },
            transactions: selected_txs,
        };
        // First validate the block template
        self.validate_block_template(&block).await?;

        // Then serialize it
        bincode::serialize(&block).map_err(|e| {
            ConsensusError::InvalidBlock(format!("Block template serialization failed: {}", e))
        })
    }

    async fn submit_block(&self, block_data: &[u8]) -> Result<(), ConsensusError> {
        let block: Block = bincode::deserialize(block_data)
            .map_err(|e| ConsensusError::InvalidBlock(format!("Deserialization failed: {}", e)))?;
        
        // Validate the block first
        self.validate_block(block_data).await?;

        // Add the block using internal async locks (no mutable self needed)
        let block_arc = Arc::new(block);
        let block_hash = block_arc.hash();

        // Store the block and header
        self.blocks
            .write()
            .await
            .insert(block_hash.clone(), block_arc.clone());
        self.headers
            .write()
            .await
            .insert(block_hash.clone(), Arc::new(block_arc.header.clone()));

        // Update total work
        let work = self.calculate_work(&block_arc.header)?;
        {
            let mut total_work = self.total_work.write().await;
            *total_work = total_work.clone() + work;
        }

        // Update tips and DAG
        self.update_tips(block_hash.clone()).await;

        // Note: Manager updates (ghostdag, reachability, pruning) require &mut self
        // These are handled in add_block() which has mutable access.
        // For submit_block via RPC, we store the block and let the internal
        // state management happen on next sync or via add_block_with_utxo.

        // Broadcast the new block
        self.broadcast_block(&block_hash).await?;

        Ok(())
    }

    async fn submit_transaction(&self, tx_data: &[u8]) -> Result<(), ConsensusError> {
        let transaction: Transaction = bincode::deserialize(tx_data).map_err(|e| {
            ConsensusError::InvalidTransaction(format!("Deserialization failed: {}", e))
        })?;

        // Validate the transaction
        self.transaction_validator
            .validate_transaction(&transaction, self)?;

        // Add to mempool
        {
            let mut mempool = self.mempool.write().await;
            let mass = self
                .mass_calculator
                .calculate_transaction_mass(&transaction);
            mempool.add_transaction(transaction, mass)?;
        }

        Ok(())
    }

    async fn broadcast_block(&self, block_hash: &Hash) -> Result<(), ConsensusError> {
        // Broadcast block hash to P2P network
        let message = block_hash.to_bytes();
        self.p2p_hub.broadcast(&message, None);
        Ok(())
    }

    async fn request_blocks(&self, hashes: &[Hash]) -> Result<(), ConsensusError> {
        // Request blocks from P2P network
        let blocks_flow = BlocksFlow::new();
        let request = blocks_flow.create_request(hashes);
        let request_data = bincode::serialize(&request).map_err(|e| {
            ConsensusError::InvalidBlock(format!("Failed to serialize block request: {}", e))
        })?;
        self.p2p_hub.broadcast(&request_data, None);
        Ok(())
    }

    async fn get_mempool_size(&self) -> usize {
        self.mempool.read().await.size()
    }

    async fn get_mempool_mass(&self) -> u64 {
        self.mempool.read().await.current_mass()
    }

    async fn get_mempool_transaction(&self, txid: &Hash) -> Option<Vec<u8>> {
        let mempool = self.mempool.read().await;
        mempool.get_transaction(txid).and_then(|entry| {
            bincode::serialize(&entry.transaction).ok()
        })
    }
}
