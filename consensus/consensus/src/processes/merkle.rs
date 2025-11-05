use jio_consensus_model::Transaction;
use jio_hashes::Hash;
use std::collections::VecDeque;

pub struct MerkleTreeBuilder {
    hashes: VecDeque<Hash>,
}

impl MerkleTreeBuilder {
    pub fn new() -> Self {
        Self {
            hashes: VecDeque::new(),
        }
    }

    pub fn add_transaction(&mut self, tx: &Transaction) {
        let tx_hash = tx.txid();
        self.hashes.push_back(tx_hash);
    }

    pub fn build(&mut self) -> Hash {
        if self.hashes.is_empty() {
            return Hash::zero();
        }

        // If odd number of hashes, duplicate the last one
        if self.hashes.len() % 2 == 1 {
            let last = self.hashes.back().cloned().unwrap();
            self.hashes.push_back(last);
        }

        while self.hashes.len() > 1 {
            let mut next_level = VecDeque::new();

            while !self.hashes.is_empty() {
                let left = self.hashes.pop_front().unwrap();
                let right = self.hashes.pop_front().unwrap();

                // Combine hashes
                let mut data = Vec::with_capacity(64);
                data.extend_from_slice(&left.to_bytes());
                data.extend_from_slice(&right.to_bytes());
                let combined = Hash::new(&data);

                next_level.push_back(combined);
            }

            self.hashes = next_level;
        }

        self.hashes.pop_front().unwrap_or_else(Hash::zero)
    }
}
