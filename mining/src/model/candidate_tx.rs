use jio_hashes::Hash;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateTx {
    pub hash: Hash,
    pub data: Vec<u8>,
    pub fee: u64,
    pub size: usize,
    pub priority: u64, // Calculated priority for mining selection
}

impl CandidateTx {
    pub fn new(data: Vec<u8>, fee: u64) -> Self {
        let hash = jio_hashes::Hash::new(&data);
        let size = data.len();
        let priority = fee / size as u64; // Simple priority calculation

        Self {
            hash,
            data,
            fee,
            size,
            priority,
        }
    }

    pub fn from_transaction(tx: &super::super::mempool::mempool::Transaction) -> Self {
        Self::new(tx.data.clone(), tx.fee)
    }
}

impl PartialEq for CandidateTx {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
    }
}

impl Eq for CandidateTx {}

impl PartialOrd for CandidateTx {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for CandidateTx {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Sort by priority descending, then by fee descending
        other
            .priority
            .cmp(&self.priority)
            .then_with(|| other.fee.cmp(&self.fee))
    }
}
