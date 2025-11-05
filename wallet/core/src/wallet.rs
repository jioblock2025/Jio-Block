use crate::Account;
use jio_consensus_core::ConsensusApi;
use jio_consensus_model::{Transaction, TxInput, TxOutput};
use jio_hashes::Hash;
use jio_wallet_keys::{DerivationPath, KeyPair, Mnemonic};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock as AsyncRwLock;

/// Main wallet structure
#[derive(Debug)]
pub struct Wallet<A: ConsensusApi> {
    consensus: Arc<AsyncRwLock<A>>,
    accounts: HashMap<String, Account>,
    mnemonic: Option<Mnemonic>,
}

impl<A: ConsensusApi> Wallet<A> {
    /// Create a new wallet with a random mnemonic
    pub fn new(consensus: Arc<AsyncRwLock<A>>) -> Self {
        let mnemonic = Some(Mnemonic::generate());
        Self {
            consensus,
            accounts: HashMap::new(),
            mnemonic,
        }
    }

    /// Create a wallet from an existing mnemonic
    pub fn from_mnemonic(consensus: Arc<AsyncRwLock<A>>, mnemonic: Mnemonic) -> Self {
        Self {
            consensus,
            accounts: HashMap::new(),
            mnemonic: Some(mnemonic),
        }
    }

    /// Create a watch-only wallet (no mnemonic)
    pub fn watch_only(consensus: Arc<AsyncRwLock<A>>) -> Self {
        Self {
            consensus,
            accounts: HashMap::new(),
            mnemonic: None,
        }
    }

    /// Get the wallet mnemonic (if available)
    pub fn mnemonic(&self) -> Option<&Mnemonic> {
        self.mnemonic.as_ref()
    }

    /// Create a new account
    pub fn create_account(&mut self, name: String) -> Result<(), WalletError> {
        if self.accounts.contains_key(&name) {
            return Err(WalletError::AccountExists(name));
        }

        let mnemonic = self.mnemonic.as_ref().ok_or(WalletError::NoMnemonic)?;

        let path = DerivationPath::bip44(self.accounts.len() as u32, 0, 0);
        let keypair = crate::Derivation::derive_from_mnemonic(mnemonic, &path);

        let account = Account::new(name.clone(), path, keypair);
        self.accounts.insert(name, account);

        Ok(())
    }

    /// Import an account from a private key
    pub fn import_account(
        &mut self,
        name: String,
        private_key: jio_crypto::PrivateKey,
    ) -> Result<(), WalletError> {
        if self.accounts.contains_key(&name) {
            return Err(WalletError::AccountExists(name));
        }

        let keypair = KeyPair::from_private_key(private_key);
        let path = DerivationPath::default(); // Default path for imported keys

        let account = Account::new(name.clone(), path, keypair);
        self.accounts.insert(name, account);

        Ok(())
    }

    /// Get an account by name
    pub fn get_account(&self, name: &str) -> Option<&Account> {
        self.accounts.get(name)
    }

    /// Get all account names
    pub fn account_names(&self) -> Vec<String> {
        self.accounts.keys().cloned().collect()
    }

    /// Get total wallet balance
    pub fn total_balance(&self) -> u64 {
        self.accounts
            .values()
            .map(|account| account.balance())
            .sum()
    }

    /// Sync wallet with the network (update UTXOs)
    pub async fn sync(&mut self) -> Result<(), WalletError> {
        for account in self.accounts.values_mut() {
            // In a real implementation, this would query the consensus layer
            // for UTXOs belonging to the account's address
            // For now, we'll leave this as a placeholder
        }
        Ok(())
    }

    /// Create a transaction
    pub fn create_transaction(
        &self,
        from_account: &str,
        to_address: &jio_wallet_keys::Address,
        amount: u64,
        fee: u64,
    ) -> Result<Transaction, WalletError> {
        let account = self
            .accounts
            .get(from_account)
            .ok_or(WalletError::AccountNotFound(from_account.to_string()))?;

        // Select UTXOs for the transaction
        let selected_utxos = account.select_utxos(amount + fee);
        if selected_utxos.is_empty() {
            return Err(WalletError::InsufficientFunds);
        }

        // Calculate total input amount
        let input_amount: u64 = selected_utxos
            .iter()
            .map(|(_, utxo)| utxo.output.value)
            .sum();

        // Create inputs
        let inputs: Vec<TxInput> = selected_utxos
            .iter()
            .map(|(outpoint, _)| TxInput {
                previous_outpoint: outpoint.clone(),
                signature_script: vec![], // Will be filled during signing
                sequence: 0,
            })
            .collect();

        // Create outputs
        let mut outputs = vec![TxOutput {
            value: amount,
            script_public_key: to_address.as_hash().to_bytes().to_vec(),
        }];

        // Add change output if necessary
        let change = input_amount - amount - fee;
        if change > 0 {
            outputs.push(TxOutput {
                value: change,
                script_public_key: account.address().as_hash().to_bytes().to_vec(),
            });
        }

        let mut tx = Transaction::new(inputs, outputs);

        // Sign the transaction
        self.sign_transaction(&mut tx, account)?;

        Ok(tx)
    }

    /// Sign a transaction with the account's key
    fn sign_transaction(&self, tx: &mut Transaction, account: &Account) -> Result<(), WalletError> {
        let tx_hash = tx.txid();

        for input in &mut tx.inputs {
            let signature = account
                .keypair
                .sign(&tx_hash)
                .map_err(|e| WalletError::SigningError(e.to_string()))?;

            // In a real implementation, you'd create a proper script sig
            // For now, we'll just store the signature
            input.signature_script = signature.to_bytes().to_vec();
        }

        Ok(())
    }

    /// Send a transaction to the network
    pub async fn send_transaction(&self, tx: &Transaction) -> Result<Hash, WalletError> {
        let tx_data =
            bincode::serialize(tx).map_err(|e| WalletError::SerializationError(e.to_string()))?;

        let consensus = self.consensus.read().await;
        consensus
            .submit_transaction(&tx_data)
            .await
            .map_err(|e| WalletError::ConsensusError(e.to_string()))?;

        Ok(tx.txid())
    }

    /// Send coins to an address
    pub async fn send_to_address(
        &self,
        from_account: &str,
        to_address: &jio_wallet_keys::Address,
        amount: u64,
        fee: u64,
    ) -> Result<Hash, WalletError> {
        let tx = self.create_transaction(from_account, to_address, amount, fee)?;
        self.send_transaction(&tx).await
    }
}

#[derive(Debug, Error)]
pub enum WalletError {
    #[error("Account '{0}' already exists")]
    AccountExists(String),
    #[error("Account '{0}' not found")]
    AccountNotFound(String),
    #[error("No mnemonic available for key derivation")]
    NoMnemonic,
    #[error("Insufficient funds")]
    InsufficientFunds,
    #[error("Transaction signing failed: {0}")]
    SigningError(String),
    #[error("Serialization error: {0}")]
    SerializationError(String),
    #[error("Consensus error: {0}")]
    ConsensusError(String),
}
