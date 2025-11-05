use jio_consensus_core::ConsensusError;
use jio_consensus_model::Block;

#[derive(Debug)]
pub struct BodyProcessor;

impl BodyProcessor {
    pub fn new() -> Self {
        Self
    }

    pub async fn process_body(&self, block: &Block) -> Result<(), ConsensusError> {
        // Process transactions in the block body
        for tx in &block.transactions {
            self.process_transaction(tx).await?;
        }

        // Validate merkle root matches calculated root
        if !block.validate_merkle_root() {
            return Err(ConsensusError::InvalidBlock("Merkle root mismatch".to_string()));
        }

        Ok(())
    }

    async fn process_transaction(&self, tx: &jio_consensus_model::Transaction) -> Result<(), ConsensusError> {
        // Process individual transaction
        // - Verify signatures
        // - Check UTXO availability
        // - Update UTXO set (in real implementation)

        // Basic validation checks
        if tx.inputs.is_empty() && !tx.is_coinbase() {
            return Err(ConsensusError::InvalidTransaction("Non-coinbase transaction has no inputs".to_string()));
        }

        // Check that coinbase has no inputs
        if tx.is_coinbase() && !tx.inputs.is_empty() {
            return Err(ConsensusError::InvalidTransaction("Coinbase transaction has inputs".to_string()));
        }

        // Check that outputs are not empty
        if tx.outputs.is_empty() {
            return Err(ConsensusError::InvalidTransaction("Transaction has no outputs".to_string()));
        }

        // Check that output values are positive
        for output in &tx.outputs {
            if output.value == 0 {
                return Err(ConsensusError::InvalidTransaction("Transaction output has zero value".to_string()));
            }
        }

        Ok(())
    }
}
