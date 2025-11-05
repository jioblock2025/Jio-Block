use jio_consensus_core::ConsensusError;
use jio_consensus_model::Transaction;
use jio_hashes::Hash;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};
use crate::processes::MassCalculator;

#[derive(Debug, Clone)]
pub struct MempoolEntry {
    pub transaction: Transaction,
    pub fee: u64,
    pub mass: u64,
    pub added_time: u64,
    pub dependencies: HashSet<Hash>,
}

impl MempoolEntry {
    pub fn new(tx: Transaction, fee: u64, mass: u64) -> Self {
        let added_time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Self {
            transaction: tx,
            fee,
            mass,
            added_time,
            dependencies: HashSet::new(),
        }
    }

    pub fn fee_per_mass(&self) -> f64 {
        if self.mass == 0 {
            0.0
        } else {
            self.fee as f64 / self.mass as f64
        }
    }
}

#[derive(Debug)]
pub struct Mempool {
    transactions: HashMap<Hash, MempoolEntry>,
    // Sort by fee per mass for efficient selection
    fee_sorted: BTreeMap<(i64, u64), Hash>, // (negated fee_per_mass * 1e8, counter) for max-heap behavior
    counter: u64, // Counter to ensure unique keys
    max_size: usize,
    max_mass: u64,
    current_mass: u64,
}

impl Mempool {
    pub fn new(max_size: usize, max_mass: u64) -> Self {
        Self {
            transactions: HashMap::new(),
            fee_sorted: BTreeMap::new(),
            counter: 0,
            max_size,
            max_mass,
            current_mass: 0,
        }
    }

    pub fn add_transaction(&mut self, tx: Transaction, mass: u64) -> Result<(), ConsensusError> {
        let txid = tx.txid();

        // Check if transaction already exists
        if self.transactions.contains_key(&txid) {
            return Err(ConsensusError::InvalidTransaction(
                "Transaction already in mempool".to_string(),
            ));
        }

        // Check size limits
        if self.transactions.len() >= self.max_size {
            return Err(ConsensusError::InvalidTransaction(
                "Mempool size limit reached".to_string(),
            ));
        }

        // Calculate fee (simplified - in real implementation would calculate properly)
        let fee = self.calculate_fee(&tx);

        // Check mass limits
        if self.current_mass + mass > self.max_mass {
            // Try to evict lower fee transactions
            self.evict_low_fee_transactions(mass)?;
        }

        let entry = MempoolEntry::new(tx, fee, mass);

        // Add to storage
        self.transactions.insert(txid.clone(), entry);
        self.current_mass += mass;

        // Add to fee-sorted index (negate for max-heap)
        let fee_key = (-(fee as f64 / mass as f64 * 1_000_000.0) as i64, self.counter);
        self.fee_sorted.insert(fee_key, txid.clone());
        self.counter += 1;

        Ok(())
    }

    pub fn remove_transaction(&mut self, txid: &Hash) -> Option<MempoolEntry> {
        if let Some(entry) = self.transactions.remove(txid) {
            self.current_mass = self.current_mass.saturating_sub(entry.mass);

            // Remove from fee-sorted index - need to find the key
            let _fee_key = (-(entry.fee as f64 / entry.mass as f64 * 1_000_000.0) as i64, 0); // dummy counter
            // Since we can't easily find the exact counter, we need to iterate to find it
            let mut to_remove = None;
            for (key, stored_txid) in &self.fee_sorted {
                if stored_txid == txid {
                    to_remove = Some(*key);
                    break;
                }
            }
            if let Some(key) = to_remove {
                self.fee_sorted.remove(&key);
            }

            Some(entry)
        } else {
            None
        }
    }

    pub fn get_transaction(&self, txid: &Hash) -> Option<&MempoolEntry> {
        self.transactions.get(txid)
    }

    pub fn select_transactions(&self, max_mass: u64) -> Vec<Transaction> {
        let mut selected = Vec::new();
        let mut total_mass = 0u64;

        // Select highest fee per mass transactions
        for txid in self.fee_sorted.values() {
            if let Some(entry) = self.transactions.get(txid) {
                if total_mass + entry.mass <= max_mass {
                    selected.push(entry.transaction.clone());
                    total_mass += entry.mass;
                } else {
                    break;
                }
            }
        }

        selected
    }

    pub fn select_transactions_with_mass_calculator(&self, mass_calculator: &MassCalculator, max_mass: u64) -> Vec<Transaction> {
        mass_calculator.select_transactions_by_mass(&self.get_all_transactions()[..], max_mass)
    }

    pub fn get_all_transactions(&self) -> Vec<&Transaction> {
        self.transactions.values().map(|entry| &entry.transaction).collect()
    }

    pub fn size(&self) -> usize {
        self.transactions.len()
    }

    pub fn current_mass(&self) -> u64 {
        self.current_mass
    }

    fn calculate_fee(&self, _tx: &Transaction) -> u64 {
        // Simplified fee calculation - in real implementation would calculate input/output values
        // For now, assume a minimum fee
        1000 // satoshis
    }

    fn evict_low_fee_transactions(&mut self, needed_mass: u64) -> Result<(), ConsensusError> {
        let mut freed_mass = 0u64;
        let mut to_evict = Vec::new();

        // Collect lowest fee transactions to evict (from the end of the sorted map)
        for (_fee_key, txid) in self.fee_sorted.iter().rev() {
            if freed_mass >= needed_mass {
                break;
            }

            if let Some(entry) = self.transactions.get(txid) {
                to_evict.push(txid.clone());
                freed_mass += entry.mass;
            }
        }

        // Evict the transactions
        for txid in to_evict {
            self.remove_transaction(&txid);
        }

        if freed_mass < needed_mass {
            return Err(ConsensusError::InvalidTransaction(
                "Cannot free enough mass from mempool".to_string(),
            ));
        }

        Ok(())
    }
}

impl Default for Mempool {
    fn default() -> Self {
        Self::new(50000, 500_000) // Default limits
    }
}
