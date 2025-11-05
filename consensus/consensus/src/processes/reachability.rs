use std::collections::{HashMap, HashSet};
use jio_consensus_core::ConsensusError;
use jio_hashes::Hash;

#[derive(Debug, Clone)]
pub struct ReachabilityManager {
    parent: HashMap<Hash, Hash>,
    children: HashMap<Hash, Vec<Hash>>,
    future_covering_set: HashMap<Hash, HashSet<Hash>>,
    interval: HashMap<Hash, (u64, u64)>, // (start, end) intervals
    next_interval_index: u64,
}

impl ReachabilityManager {
    pub fn new() -> Self {
        Self {
            parent: HashMap::new(),
            children: HashMap::new(),
            future_covering_set: HashMap::new(),
            interval: HashMap::new(),
            next_interval_index: 0,
        }
    }

    pub fn add_block(&mut self, block_hash: Hash, selected_parent: Hash) -> Result<(), ConsensusError> {
        // Set parent relationship
        self.parent.insert(block_hash.clone(), selected_parent.clone());

        // Add to children
        self.children.entry(selected_parent)
            .or_insert_with(Vec::new)
            .push(block_hash.clone());

        // Assign interval
        let interval_start = self.next_interval_index;
        self.next_interval_index += 1;
        let interval_end = self.next_interval_index;

        self.interval.insert(block_hash.clone(), (interval_start, interval_end));

        // Update future covering sets
        self.update_future_covering_sets(&block_hash)?;

        Ok(())
    }

    fn update_future_covering_sets(&mut self, block_hash: &Hash) -> Result<(), ConsensusError> {
        let mut covering_set = HashSet::new();

        // Add the block itself
        covering_set.insert(block_hash.clone());

        // Add future covering sets of children
        if let Some(children) = self.children.get(block_hash) {
            for child in children {
                if let Some(child_set) = self.future_covering_set.get(child) {
                    covering_set.extend(child_set.clone());
                }
            }
        }

        self.future_covering_set.insert(block_hash.clone(), covering_set);

        // Propagate to ancestors
        self.propagate_covering_set_changes(block_hash)?;

        Ok(())
    }

    fn propagate_covering_set_changes(&mut self, block_hash: &Hash) -> Result<(), ConsensusError> {
        let mut current = block_hash.clone();
        let mut visited = HashSet::new();

        while let Some(parent) = self.parent.get(&current) {
            if visited.contains(parent) {
                break; // Prevent cycles
            }
            visited.insert(parent.clone());

            // Update parent's covering set
            let mut new_set = HashSet::new();
            new_set.insert(parent.clone());

            if let Some(siblings) = self.children.get(parent) {
                for sibling in siblings {
                    if let Some(sibling_set) = self.future_covering_set.get(sibling) {
                        new_set.extend(sibling_set.clone());
                    }
                }
            }

            self.future_covering_set.insert(parent.clone(), new_set);
            current = parent.clone();
        }

        Ok(())
    }

    pub fn is_reachable(&self, from: &Hash, to: &Hash) -> bool {
        if from == to {
            return true;
        }

        let from_interval = match self.interval.get(from) {
            Some(interval) => interval,
            None => return false,
        };

        let to_interval = match self.interval.get(to) {
            Some(interval) => interval,
            None => return false,
        };

        // Check if 'to' is in the future of 'from'
        from_interval.0 <= to_interval.0 && to_interval.1 <= from_interval.1
    }

    pub fn get_future_covering_set(&self, block_hash: &Hash) -> Option<&HashSet<Hash>> {
        self.future_covering_set.get(block_hash)
    }

    pub fn get_interval(&self, block_hash: &Hash) -> Option<(u64, u64)> {
        self.interval.get(block_hash).cloned()
    }

    pub fn validate_reachability(&self, block_hash: &Hash, parents: &[Hash]) -> Result<(), ConsensusError> {
        for parent in parents {
            if !self.is_reachable(parent, block_hash) {
                return Err(ConsensusError::InvalidBlock(
                    format!("Block {} is not reachable from parent {}", block_hash, parent)
                ));
            }
        }

        Ok(())
    }

    pub fn find_anticone(&self, block_hash: &Hash, tips: &[Hash]) -> HashSet<Hash> {
        let mut anticone = HashSet::new();

        for tip in tips {
            if !self.is_reachable(block_hash, tip) && !self.is_reachable(tip, block_hash) {
                anticone.insert(tip.clone());
            }
        }

        anticone
    }
}
