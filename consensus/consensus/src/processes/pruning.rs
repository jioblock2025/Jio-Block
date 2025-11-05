use std::collections::HashMap;
use jio_consensus_core::ConsensusError;
use jio_hashes::Hash;

#[derive(Debug)]
pub struct PruningManager {
    block_depth: HashMap<Hash, u64>,
    pruning_point: Hash,
    finality_depth: u64,
    pruning_depth: u64,
}

impl PruningManager {
    pub fn new(finality_depth: u64, pruning_depth: u64) -> Self {
        Self {
            block_depth: HashMap::new(),
            pruning_point: Hash::zero(), // Will be set to genesis initially
            finality_depth,
            pruning_depth,
        }
    }

    pub fn add_block(&mut self, block_hash: Hash, parents: &[Hash]) -> Result<(), ConsensusError> {
        // Calculate depth for the new block
        let depth = if parents.is_empty() {
            0 // Genesis
        } else {
            parents.iter()
                .filter_map(|p| self.block_depth.get(p))
                .max()
                .unwrap_or(&0) + 1
        };

        self.block_depth.insert(block_hash, depth);

        // Update pruning point if necessary
        self.update_pruning_point()?;

        Ok(())
    }

    fn update_pruning_point(&mut self) -> Result<(), ConsensusError> {
        // Find the deepest block that is at least finality_depth behind the current tips
        // Simplified implementation - in practice, this would be more complex

        let max_depth = self.block_depth.values().max().cloned().unwrap_or(0);

        if max_depth >= self.finality_depth {
            let target_depth = max_depth - self.finality_depth;

            // Find a block at the target depth that can serve as pruning point
            for (hash, depth) in &self.block_depth {
                if *depth == target_depth {
                    self.pruning_point = hash.clone();
                    break;
                }
            }
        }

        Ok(())
    }

    pub fn get_pruning_point(&self) -> Hash {
        self.pruning_point.clone()
    }

    pub fn is_prunable(&self, block_hash: &Hash) -> bool {
        if let Some(depth) = self.block_depth.get(block_hash) {
            let max_depth = self.block_depth.values().max().cloned().unwrap_or(0);
            max_depth.saturating_sub(*depth) >= self.pruning_depth
        } else {
            false
        }
    }

    pub fn get_prunable_blocks(&self) -> Vec<Hash> {
        self.block_depth.iter()
            .filter(|(_, depth)| {
                let max_depth = self.block_depth.values().max().cloned().unwrap_or(0);
                max_depth.saturating_sub(**depth) >= self.pruning_depth
            })
            .map(|(hash, _)| hash.clone())
            .collect()
    }

    pub fn prune_blocks(&mut self, blocks_to_prune: &[Hash]) -> Result<(), ConsensusError> {
        for block_hash in blocks_to_prune {
            self.block_depth.remove(block_hash);
        }

        // After pruning, update the pruning point
        self.update_pruning_point()?;

        Ok(())
    }

    pub fn get_block_depth(&self, block_hash: &Hash) -> Option<u64> {
        self.block_depth.get(block_hash).cloned()
    }

    pub fn validate_pruning(&self, block_hash: &Hash) -> Result<(), ConsensusError> {
        // Ensure the block is not being pruned prematurely
        if self.is_prunable(block_hash) {
            return Err(ConsensusError::InvalidBlock(
                format!("Block {} is being pruned prematurely", block_hash)
            ));
        }

        Ok(())
    }

    pub fn get_finality_point(&self, block_hash: &Hash) -> Option<Hash> {
        let depth = self.get_block_depth(block_hash)?;
        if depth >= self.finality_depth {
            Some(self.pruning_point.clone())
        } else {
            None
        }
    }

    pub fn calculate_dag_size(&self) -> usize {
        self.block_depth.len()
    }

    pub fn get_blocks_at_depth(&self, target_depth: u64) -> Vec<Hash> {
        self.block_depth.iter()
            .filter(|(_, depth)| **depth == target_depth)
            .map(|(hash, _)| hash.clone())
            .collect()
    }
}
