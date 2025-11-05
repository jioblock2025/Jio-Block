use jio_consensus_model::{Outpoint, UtxoEntry};
use jio_hashes::Hash;
use jio_wallet_keys::{Address, DerivationPath, KeyPair};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Wallet account containing keys and UTXOs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub name: String,
    pub derivation_path: DerivationPath,
    pub keypair: KeyPair,
    pub utxos: HashMap<Outpoint, UtxoEntry>,
}

impl Account {
    /// Create a new account
    pub fn new(name: String, derivation_path: DerivationPath, keypair: KeyPair) -> Self {
        Self {
            name,
            derivation_path,
            keypair,
            utxos: HashMap::new(),
        }
    }

    /// Get the account address
    pub fn address(&self) -> Address {
        self.keypair.address()
    }

    /// Get the total balance in satoshis
    pub fn balance(&self) -> u64 {
        self.utxos.values().map(|utxo| utxo.output.value).sum()
    }

    /// Add a UTXO to the account
    pub fn add_utxo(&mut self, outpoint: Outpoint, utxo: UtxoEntry) {
        self.utxos.insert(outpoint, utxo);
    }

    /// Remove a UTXO from the account
    pub fn remove_utxo(&mut self, outpoint: &Outpoint) {
        self.utxos.remove(outpoint);
    }

    /// Get all spendable UTXOs
    pub fn spendable_utxos(&self) -> Vec<(Outpoint, UtxoEntry)> {
        self.utxos
            .iter()
            .map(|(outpoint, utxo)| (outpoint.clone(), utxo.clone()))
            .collect()
    }

    /// Select UTXOs for a given amount (simplified - just takes the first ones)
    pub fn select_utxos(&self, amount: u64) -> Vec<(Outpoint, UtxoEntry)> {
        let mut selected = Vec::new();
        let mut total = 0u64;

        for (outpoint, utxo) in &self.utxos {
            if total >= amount {
                break;
            }
            selected.push((outpoint.clone(), utxo.clone()));
            total += utxo.output.value;
        }

        if total >= amount {
            selected
        } else {
            Vec::new() // Insufficient funds
        }
    }
}
