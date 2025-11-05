use jio_consensus_core::ConsensusError;
use jio_consensus_model::BlockHeader;
use jio_math::Difficulty;
use jio_hashes::{Hash, heavy_hash};

#[derive(Debug)]
pub struct HeaderProcessor {
    current_difficulty: Difficulty,
}

impl HeaderProcessor {
    pub fn new(current_difficulty: Difficulty) -> Self {
        Self { current_difficulty }
    }

    pub async fn process_header(&self, header: &BlockHeader) -> Result<(), ConsensusError> {
        // Validate timestamp
        self.validate_timestamp(header.timestamp)?;

        // Validate difficulty
        self.validate_difficulty(header.bits)?;

        // Validate PoW
        self.validate_pow(header)?;

        // Validate parents (GHOSTDAG)
        self.validate_parents(header)?;

        Ok(())
    }

    fn validate_timestamp(&self, timestamp: u64) -> Result<(), ConsensusError> {
        // Check timestamp is not too far in the future
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        if timestamp > now + 7200 { // 2 hours tolerance
            return Err(ConsensusError::InvalidBlock("Timestamp too far in future".to_string()));
        }

        Ok(())
    }

    fn validate_difficulty(&self, bits: u32) -> Result<(), ConsensusError> {
        let header_difficulty = Difficulty::from_compact(bits);

        // Check difficulty is within acceptable range
        if header_difficulty.target.is_zero() {
            return Err(ConsensusError::InvalidBlock("Invalid difficulty target".to_string()));
        }

        Ok(())
    }

    fn validate_pow(&self, header: &BlockHeader) -> Result<(), ConsensusError> {
        let pow_hash = heavy_hash(&header.hash().to_bytes());
        let hash_uint = jio_math::Uint256::from_bytes_be(&pow_hash.to_bytes());

        if !self.current_difficulty.check_pow(&hash_uint) {
            return Err(ConsensusError::InsufficientWork("PoW hash does not meet difficulty target".to_string()));
        }

        Ok(())
    }

    fn validate_parents(&self, header: &BlockHeader) -> Result<(), ConsensusError> {
        // Check that header has at least one parent (except genesis)
        if header.parents.is_empty() && header.hash() != Hash::new(b"genesis") {
            return Err(ConsensusError::InvalidBlock("Non-genesis block must have parents".to_string()));
        }

        // Check for duplicate parents
        let mut seen_parents = std::collections::HashSet::new();
        for parent in &header.parents {
            if !seen_parents.insert(parent) {
                return Err(ConsensusError::InvalidBlock("Duplicate parent hashes found".to_string()));
            }
        }

        // Check that parents are not the block itself (cyclic reference)
        let block_hash = header.hash();
        if header.parents.contains(&block_hash) {
            return Err(ConsensusError::InvalidBlock("Block cannot be its own parent".to_string()));
        }

        // Additional parent validation would check parent existence in DAG
        // For now, basic structure check

        Ok(())
    }
}
