use std::collections::{HashMap, HashSet, VecDeque};
use jio_consensus_core::ConsensusError;
use jio_hashes::Hash;

#[derive(Debug, Clone)]
pub struct GhostdagManager {
    block_parents: HashMap<Hash, Vec<Hash>>,
    block_children: HashMap<Hash, Vec<Hash>>,
    blue_score: HashMap<Hash, u64>,
    selected_parent: HashMap<Hash, Hash>,
    merge_set: HashMap<Hash, HashSet<Hash>>,
}

impl GhostdagManager {
    pub fn new() -> Self {
        Self {
            block_parents: HashMap::new(),
            block_children: HashMap::new(),
            blue_score: HashMap::new(),
            selected_parent: HashMap::new(),
            merge_set: HashMap::new(),
        }
    }

    pub fn add_block(&mut self, block_hash: Hash, parents: Vec<Hash>) -> Result<(), ConsensusError> {
        // Store parents
        self.block_parents.insert(block_hash.clone(), parents.clone());

        // Update children
        for parent in &parents {
            self.block_children.entry(parent.clone())
                .or_insert_with(Vec::new)
                .push(block_hash.clone());
        }

        // Calculate blue score
        let blue_score = self.calculate_blue_score(&block_hash)?;
        self.blue_score.insert(block_hash.clone(), blue_score);

        // Find selected parent
        let selected_parent = self.find_selected_parent(&block_hash)?;
        self.selected_parent.insert(block_hash.clone(), selected_parent);

        // Calculate merge set
        let merge_set = self.calculate_merge_set(&block_hash)?;
        self.merge_set.insert(block_hash, merge_set);

        Ok(())
    }

    fn calculate_blue_score(&self, block_hash: &Hash) -> Result<u64, ConsensusError> {
        let parents = self.block_parents.get(block_hash)
            .ok_or_else(|| ConsensusError::InvalidBlock("Block parents not found".to_string()))?;

        if parents.is_empty() {
            return Ok(0); // Genesis block
        }

        let max_parent_score = parents.iter()
            .filter_map(|p| self.blue_score.get(p))
            .max()
            .unwrap_or(&0);

        Ok(max_parent_score + 1)
    }

    fn find_selected_parent(&self, block_hash: &Hash) -> Result<Hash, ConsensusError> {
        let parents = self.block_parents.get(block_hash)
            .ok_or_else(|| ConsensusError::InvalidBlock("Block parents not found".to_string()))?;

        if parents.is_empty() {
            return Err(ConsensusError::InvalidBlock("Block must have parents".to_string()));
        }

        // Select parent with highest blue score
        let selected = parents.iter()
            .max_by_key(|p| self.blue_score.get(p).unwrap_or(&0))
            .ok_or_else(|| ConsensusError::InvalidBlock("No valid parent found".to_string()))?
            .clone();

        Ok(selected)
    }

    fn calculate_merge_set(&self, block_hash: &Hash) -> Result<HashSet<Hash>, ConsensusError> {
        let selected_parent = self.selected_parent.get(block_hash)
            .ok_or_else(|| ConsensusError::InvalidBlock("Selected parent not found".to_string()))?;

        let mut merge_set = HashSet::new();
        let mut queue = VecDeque::new();
        let mut visited = HashSet::new();

        queue.push_back(selected_parent.clone());
        visited.insert(selected_parent.clone());

        while let Some(current) = queue.pop_front() {
            merge_set.insert(current.clone());

            if let Some(parents) = self.block_parents.get(&current) {
                for parent in parents {
                    if !visited.contains(parent) {
                        visited.insert(parent.clone());
                        queue.push_back(parent.clone());
                    }
                }
            }
        }

        Ok(merge_set)
    }

    pub fn get_blue_score(&self, block_hash: &Hash) -> Option<u64> {
        self.blue_score.get(block_hash).cloned()
    }

    pub fn get_selected_parent(&self, block_hash: &Hash) -> Option<Hash> {
        self.selected_parent.get(block_hash).cloned()
    }

    pub fn get_merge_set(&self, block_hash: &Hash) -> Option<&HashSet<Hash>> {
        self.merge_set.get(block_hash)
    }

    pub fn is_blue(&self, block_hash: &Hash, anticone: &HashSet<Hash>) -> bool {
        // Simplified blue check - in full implementation, this would check against k-cluster
        // For now, assume blocks are blue if they don't conflict
        !anticone.contains(block_hash)
    }

    pub fn validate_ghostdag_order(&self, block_hash: &Hash) -> Result<(), ConsensusError> {
        let blue_score = self.get_blue_score(block_hash)
            .ok_or_else(|| ConsensusError::InvalidBlock("Blue score not found".to_string()))?;

        // Check that blue score is consistent with parents
        let parents = self.block_parents.get(block_hash)
            .ok_or_else(|| ConsensusError::InvalidBlock("Parents not found".to_string()))?;

        for parent in parents {
            if let Some(parent_score) = self.blue_score.get(parent) {
                if *parent_score >= blue_score {
                    return Err(ConsensusError::InvalidBlock("Invalid blue score ordering".to_string()));
                }
            }
        }

        Ok(())
    }
}
