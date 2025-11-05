use jio_consensus_model::{Block, Transaction};
use jio_hashes::Hash;
use std::sync::Arc;
use std::collections::HashSet;
use std::sync::RwLock;

#[derive(Debug, Clone)]
pub enum RelayMessage {
    Block(Arc<Block>),
    Transaction(Arc<Transaction>),
    Inv(Vec<Hash>), // Inventory vector
}

pub struct RelayFlow {
    seen_blocks: Arc<RwLock<HashSet<Hash>>>,
    seen_transactions: Arc<RwLock<HashSet<Hash>>>,
}

impl RelayFlow {
    pub fn new() -> Self {
        Self {
            seen_blocks: Arc::new(RwLock::new(HashSet::new())),
            seen_transactions: Arc::new(RwLock::new(HashSet::new())),
        }
    }

    pub fn should_relay_block(&self, block_hash: &Hash) -> bool {
        // Check if we've seen this block before
        let seen_blocks = self.seen_blocks.read().unwrap();
        !seen_blocks.contains(block_hash)
    }

    pub fn should_relay_transaction(&self, tx_hash: &Hash) -> bool {
        // Check if we've seen this transaction before
        let seen_transactions = self.seen_transactions.read().unwrap();
        !seen_transactions.contains(tx_hash)
    }

    pub fn mark_block_seen(&self, block_hash: &Hash) {
        let mut seen_blocks = self.seen_blocks.write().unwrap();
        seen_blocks.insert(block_hash.clone());
    }

    pub fn mark_transaction_seen(&self, tx_hash: &Hash) {
        let mut seen_transactions = self.seen_transactions.write().unwrap();
        seen_transactions.insert(tx_hash.clone());
    }

    pub fn create_inventory(&self, items: Vec<Hash>) -> RelayMessage {
        RelayMessage::Inv(items)
    }

    pub fn process_inventory(&self, inv: &[Hash]) -> Vec<Hash> {
        // Return hashes we don't have
        let mut unknown_hashes = Vec::new();

        for hash in inv {
            let seen_blocks = self.seen_blocks.read().unwrap();
            let seen_transactions = self.seen_transactions.read().unwrap();

            if !seen_blocks.contains(hash) && !seen_transactions.contains(hash) {
                unknown_hashes.push(hash.clone());
            }
        }

        unknown_hashes
    }

    pub fn broadcast_block(&self, block: Arc<Block>) {
        let block_hash = block.header.hash();
        self.mark_block_seen(&block_hash);

        // Broadcast block to all connected peers
        // Implementation would use the hub to broadcast
        println!("Broadcasting block: {:?}", block_hash);
    }

    pub fn broadcast_transaction(&self, transaction: Arc<Transaction>) {
        let tx_hash = transaction.txid();
        self.mark_transaction_seen(&tx_hash);

        // Broadcast transaction to all connected peers
        // Implementation would use the hub to broadcast
        println!("Broadcasting transaction: {:?}", tx_hash);
    }
}
