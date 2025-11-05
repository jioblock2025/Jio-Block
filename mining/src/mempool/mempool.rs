use jio_hashes::Hash;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Transaction {
    pub data: Vec<u8>,
    pub hash: Hash,
    pub fee: u64,
}

pub struct TransactionPool {
    transactions: HashMap<Hash, Transaction>,
    max_size: usize,
}

impl TransactionPool {
    pub fn new() -> Self {
        Self {
            transactions: HashMap::new(),
            max_size: 1000, // Configurable max size
        }
    }

    pub fn add_transaction(&mut self, tx_data: Vec<u8>) -> Result<(), MempoolError> {
        let hash = jio_hashes::Hash::new(&tx_data);
        let fee = self.calculate_fee(&tx_data); // Simplified fee calculation

        if self.transactions.len() >= self.max_size {
            return Err(MempoolError::PoolFull);
        }

        let tx = Transaction {
            data: tx_data,
            hash: hash.clone(),
            fee,
        };

        self.transactions.insert(hash, tx);
        Ok(())
    }

    pub fn remove_transaction(&mut self, hash: &Hash) -> Option<Transaction> {
        self.transactions.remove(hash)
    }

    pub fn get_transaction(&self, hash: &Hash) -> Option<&Transaction> {
        self.transactions.get(hash)
    }

    pub fn get_transactions_for_block(&self) -> Vec<Vec<u8>> {
        // Sort by fee descending and take top transactions
        let mut txs: Vec<_> = self.transactions.values().collect();
        txs.sort_by(|a, b| b.fee.cmp(&a.fee));

        txs.into_iter()
            .take(100) // Max transactions per block
            .map(|tx| tx.data.clone())
            .collect()
    }

    pub fn size(&self) -> usize {
        self.transactions.len()
    }

    fn calculate_fee(&self, tx_data: &[u8]) -> u64 {
        // Simplified: fee based on transaction size
        (tx_data.len() as u64) * 10
    }
}

#[derive(Debug)]
pub enum MempoolError {
    PoolFull,
    InvalidTransaction,
}

impl std::fmt::Display for MempoolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MempoolError::PoolFull => write!(f, "Transaction pool is full"),
            MempoolError::InvalidTransaction => write!(f, "Invalid transaction"),
        }
    }
}

impl std::error::Error for MempoolError {}
