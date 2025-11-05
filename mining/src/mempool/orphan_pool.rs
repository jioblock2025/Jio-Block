use jio_hashes::Hash;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct OrphanTransaction {
    pub data: Vec<u8>,
    pub hash: Hash,
    pub missing_parents: Vec<Hash>,
}

pub struct OrphanPool {
    orphans: HashMap<Hash, OrphanTransaction>,
    max_size: usize,
}

impl OrphanPool {
    pub fn new() -> Self {
        Self {
            orphans: HashMap::new(),
            max_size: 100, // Configurable max size
        }
    }

    pub fn add_orphan(
        &mut self,
        tx_data: Vec<u8>,
        missing_parents: Vec<Hash>,
    ) -> Result<(), OrphanError> {
        let hash = jio_hashes::Hash::new(&tx_data);

        if self.orphans.len() >= self.max_size {
            return Err(OrphanError::PoolFull);
        }

        let orphan = OrphanTransaction {
            data: tx_data,
            hash: hash.clone(),
            missing_parents,
        };

        self.orphans.insert(hash, orphan);
        Ok(())
    }

    pub fn remove_orphan(&mut self, hash: &Hash) -> Option<OrphanTransaction> {
        self.orphans.remove(hash)
    }

    pub fn get_orphans_for_parent(&self, parent_hash: &Hash) -> Vec<&OrphanTransaction> {
        self.orphans
            .values()
            .filter(|orphan| orphan.missing_parents.contains(parent_hash))
            .collect()
    }

    pub fn has_orphan(&self, hash: &Hash) -> bool {
        self.orphans.contains_key(hash)
    }

    pub fn size(&self) -> usize {
        self.orphans.len()
    }

    pub fn clear_expired(&mut self) {
        // In a real implementation, this would check timestamps and remove old orphans
        // For now, just a placeholder
    }
}

#[derive(Debug)]
pub enum OrphanError {
    PoolFull,
}

impl std::fmt::Display for OrphanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrphanError::PoolFull => write!(f, "Orphan pool is full"),
        }
    }
}

impl std::error::Error for OrphanError {}
