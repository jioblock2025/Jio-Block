use crate::header::BlockHeader;
use crate::transaction::Transaction;
use jio_hashes::{Hash, MerkleTree};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<Transaction>,
}

impl Block {
    pub fn new(header: BlockHeader, transactions: Vec<Transaction>) -> Self {
        Self {
            header,
            transactions,
        }
    }

    pub fn hash(&self) -> Hash {
        self.header.hash()
    }

    pub fn pow_hash(&self) -> Hash {
        self.header.pow_hash()
    }

    pub fn calculate_merkle_root(&self) -> Hash {
        let txids: Vec<Hash> = self.transactions.iter().map(|tx| tx.txid()).collect();
        MerkleTree::new(txids).root
    }

    pub fn validate_merkle_root(&self) -> bool {
        self.calculate_merkle_root() == self.header.hash_merkle_root
    }

    pub fn is_genesis(&self) -> bool {
        self.header.parents.is_empty()
    }

    pub fn total_fees(&self, get_utxo: impl Fn(&crate::transaction::Outpoint) -> Option<crate::UtxoEntry>) -> u64 {
        self.transactions.iter()
            .filter(|tx| !tx.is_coinbase())
            .map(|tx| tx.fee(&get_utxo).max(0) as u64)
            .sum()
    }

    pub fn size(&self) -> usize {
        bincode::serialize(self).unwrap().len()
    }

    pub fn weight(&self) -> usize {
        // Simplified weight calculation - in reality this would be more complex
        self.size()
    }
}
