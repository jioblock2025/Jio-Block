use jio_consensus_core::ConsensusError;
use jio_consensus_model::Block;
use crate::ConsensusManager;
use std::collections::HashSet;
use tracing::instrument;

#[derive(Debug)]
pub struct BlockValidator;

impl BlockValidator {
    pub fn new() -> Self {
        Self
    }

    #[instrument(skip(self, block, consensus_manager), name = "validator.validate_block")]
    pub async fn validate_block(&self, block: &Block, consensus_manager: &ConsensusManager) -> Result<(), ConsensusError> {
        // Sanity: parents present unless genesis (no tips yet)
        let tips = consensus_manager.get_tips().await;
        if tips.len() > 0 && block.header.parents.is_empty() {
            return Err(ConsensusError::InvalidBlock("Header has no parents".to_string()));
        }

        // Sanity: no duplicate parents and reasonable max parents (k+1 bound)
        let mut set = HashSet::new();
        for p in &block.header.parents {
            if !set.insert(p) {
                return Err(ConsensusError::InvalidBlock("Duplicate parent in header".to_string()));
            }
        }
        let k = consensus_manager.ghostdag_k();
        if block.header.parents.len() > (k as usize + 1) {
            return Err(ConsensusError::InvalidBlock("Too many parents".to_string()));
        }

        // Sanity: timestamp skew within window (±2h) and not absurdly old (>30d)
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let ts = block.header.timestamp as i64;
        let now_i = now as i64;
        let skew = 2 * 60 * 60; // 2h
        if ts > now_i + skew || ts < now_i - (30 * 24 * 60 * 60) {
            return Err(ConsensusError::InvalidBlock("Header timestamp out of bounds".to_string()));
        }

        // Header validation
        self.validate_header(&block.header)?;

        // Body validation
        self.validate_body(block)?;

        // Block-level rules: duplicate transactions and mass limit
        {
            let mut seen_txids = HashSet::new();
            let mut total_mass: u64 = 0;
            for tx in &block.transactions {
                let txid = tx.txid();
                if !seen_txids.insert(txid) {
                    return Err(ConsensusError::InvalidBlock("Duplicate transaction in block".to_string()));
                }
                total_mass = total_mass.saturating_add(consensus_manager.calculate_transaction_mass(tx));
                if total_mass > consensus_manager.max_block_mass() {
                    return Err(ConsensusError::InvalidBlock("Block exceeds max mass".to_string()));
                }
            }
        }

        // Transaction validation
        for tx in &block.transactions {
            self.validate_transaction(tx, consensus_manager)?;
        }

        Ok(())
    }

    fn validate_header(&self, header: &jio_consensus_model::BlockHeader) -> Result<(), ConsensusError> {
        // Check timestamp
        if header.timestamp == 0 {
            return Err(ConsensusError::InvalidBlock("Invalid timestamp".to_string()));
        }

        // Check bits (difficulty)
        if header.bits == 0 {
            return Err(ConsensusError::InvalidBlock("Invalid difficulty bits".to_string()));
        }

        // Check nonce - validate that the PoW hash meets the difficulty target
        let pow_hash = header.pow_hash();
        let difficulty = jio_math::Difficulty::from_compact(header.bits);
        let hash_value = jio_math::Uint256::from_bytes_be(&pow_hash.to_bytes());

        if !difficulty.check_pow(&hash_value) {
            return Err(ConsensusError::InvalidBlock("PoW hash does not meet difficulty target".to_string()));
        }

        // Additional header validations can be added here

        Ok(())
    }

    fn validate_body(&self, block: &Block) -> Result<(), ConsensusError> {
        // Check if block has at least one transaction (coinbase)
        if block.transactions.is_empty() {
            return Err(ConsensusError::InvalidBlock("Block has no transactions".to_string()));
        }

        // Check coinbase transaction
        let coinbase = &block.transactions[0];
        if !coinbase.is_coinbase() {
            return Err(ConsensusError::InvalidBlock("First transaction is not coinbase".to_string()));
        }

        Ok(())
    }

    fn validate_transaction(&self, tx: &jio_consensus_model::Transaction, consensus_manager: &ConsensusManager) -> Result<(), ConsensusError> {
        // Use the transaction validator for proper validation
        consensus_manager.transaction_validator.validate_transaction(tx, consensus_manager)
    }
}
