use jio_consensus_core::ConsensusError;
use jio_consensus_model::{Transaction, TxInput};
use jio_crypto::{verify_signature, PublicKey, Signature};
use crate::ConsensusManager;

#[derive(Debug)]
pub struct TransactionValidator;

impl TransactionValidator {
    pub fn new() -> Self {
        Self
    }

    pub fn validate_transaction(&self, tx: &Transaction, consensus_manager: &ConsensusManager) -> Result<(), ConsensusError> {
        // Basic structure validation
        self.validate_structure(tx)?;

        // Signature validation
        self.validate_signatures(tx)?;

        // Amount validation
        self.validate_amounts(tx, consensus_manager)?;

        Ok(())
    }

    fn validate_structure(&self, tx: &Transaction) -> Result<(), ConsensusError> {
        // Check version
        if tx.version == 0 {
            return Err(ConsensusError::InvalidTransaction("Invalid transaction version".to_string()));
        }

        // Check inputs
        if tx.inputs.is_empty() && !tx.is_coinbase() {
            return Err(ConsensusError::InvalidTransaction("Transaction has no inputs".to_string()));
        }

        // Check outputs
        if tx.outputs.is_empty() {
            return Err(ConsensusError::InvalidTransaction("Transaction has no outputs".to_string()));
        }

        // Check for duplicate inputs
        let mut seen_inputs = std::collections::HashSet::new();
        for input in &tx.inputs {
            let input_key = (input.previous_outpoint.txid.clone(), input.previous_outpoint.index);
            if !seen_inputs.insert(input_key) {
                return Err(ConsensusError::InvalidTransaction("Duplicate transaction inputs".to_string()));
            }
        }

        // Validate each output
        for output in &tx.outputs {
            if output.value == 0 {
                return Err(ConsensusError::InvalidTransaction("Output value cannot be zero".to_string()));
            }
            if output.script_public_key.is_empty() {
                return Err(ConsensusError::InvalidTransaction("Output script cannot be empty".to_string()));
            }
        }

        Ok(())
    }

    fn validate_signatures(&self, tx: &Transaction) -> Result<(), ConsensusError> {
        if tx.is_coinbase() {
            return Ok(()); // Coinbase transactions don't need signatures
        }

        // For each input, validate signature
        for (input_index, input) in tx.inputs.iter().enumerate() {
            self.validate_input_signature(tx, input, input_index)?;
        }

        Ok(())
    }

    fn validate_input_signature(&self, tx: &Transaction, input: &TxInput, input_index: usize) -> Result<(), ConsensusError> {
        // Extract public key from script
        let pubkey = self.extract_public_key_from_script(&input.signature_script)?;

        // Create the transaction hash for signing (simplified - exclude signature scripts)
        let mut tx_for_signing = tx.clone();
        for inp in &mut tx_for_signing.inputs {
            inp.signature_script.clear();
        }
        let tx_hash = tx_for_signing.txid();

        // Extract signature from script
        let signature = self.extract_signature_from_script(&input.signature_script)?;

        // Verify signature
        if !verify_signature(&pubkey, &tx_hash.to_bytes(), &signature).map_err(|_| ConsensusError::InvalidTransaction("Signature verification failed".to_string()))? {
            return Err(ConsensusError::InvalidTransaction(
                format!("Invalid signature for input {}", input_index)
            ));
        }

        Ok(())
    }

    fn extract_public_key_from_script(&self, script: &[u8]) -> Result<PublicKey, ConsensusError> {
        // Simplified script parsing - assume P2PKH format
        if script.len() < 67 { // Minimum script size for P2PKH
            return Err(ConsensusError::InvalidTransaction("Script too short for public key".to_string()));
        }

        // Extract public key (simplified - in real implementation, parse script properly)
        let pubkey_bytes = &script[1..66]; // Skip OP_DATA, take 65 bytes
        PublicKey::from_slice(pubkey_bytes)
            .map_err(|_| ConsensusError::InvalidTransaction("Invalid public key in script".to_string()))
    }

    fn extract_signature_from_script(&self, script: &[u8]) -> Result<Signature, ConsensusError> {
        // Simplified signature extraction
        if script.len() < 73 { // Minimum signature size + other data
            return Err(ConsensusError::InvalidTransaction("Script too short for signature".to_string()));
        }

        // Extract signature (simplified)
        let sig_len = script[script.len() - 73] as usize;
        if sig_len > 72 || script.len() < 73 + sig_len {
            return Err(ConsensusError::InvalidTransaction("Invalid signature length".to_string()));
        }

        let sig_bytes = &script[script.len() - sig_len..];
        Signature::from_compact(sig_bytes)
            .map_err(|_| ConsensusError::InvalidTransaction("Invalid signature format".to_string()))
    }

    fn validate_amounts(&self, tx: &Transaction, consensus_manager: &ConsensusManager) -> Result<(), ConsensusError> {
        // Check that output amounts don't exceed input amounts
        // Check that all inputs exist in UTXO set
        let mut total_input = 0u64;
        for input in &tx.inputs {
            if tx.is_coinbase() {
                continue; // Coinbase inputs don't reference UTXOs
            }

            match consensus_manager.get_utxo(&input.previous_outpoint)? {
                Some(utxo) => {
                    total_input += utxo.output.value;
                }
                None => {
                    return Err(ConsensusError::InvalidTransaction(
                        format!("Input UTXO not found: {}:{}", input.previous_outpoint.txid, input.previous_outpoint.index)
                    ));
                }
            }
        }

        let total_output: u64 = tx.outputs.iter()
            .map(|output| output.value)
            .sum();

        if total_output > total_input {
            return Err(ConsensusError::InvalidTransaction("Output amount exceeds input amount".to_string()));
        }

        Ok(())
    }

    pub fn calculate_fee(&self, _tx: &Transaction) -> u64 {
        // Simplified fee calculation
        // In real implementation, would subtract actual input values from output values
        0 // Placeholder
    }
}
