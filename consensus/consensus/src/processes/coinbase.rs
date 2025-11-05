use jio_consensus_core::{ConsensusError, constants::{INITIAL_REWARD, HALVING_INTERVAL}};
use jio_consensus_model::{Transaction, TxInput, TxOutput, Outpoint};
use jio_hashes::Hash;

#[derive(Debug, Clone)]
pub struct AuxiliaryProof {
    pub chain_id: u32,
    pub hash: Hash,
    pub target: Hash,
}

#[derive(Debug, Clone)]
pub struct MergedMiningData {
    pub auxiliary_proofs: Vec<AuxiliaryProof>,
    pub merge_mining_hash: Hash,
}

#[derive(Debug)]
pub struct CoinbaseManager {
    merged_mining_enabled: bool,
}

impl CoinbaseManager {
    pub fn new() -> Self {
        Self {
            merged_mining_enabled: true, // Enable by default
        }
    }

    pub fn with_merged_mining(mut self, enabled: bool) -> Self {
        self.merged_mining_enabled = enabled;
        self
    }

    pub fn create_coinbase(&self, block_height: u64, miner_address: &[u8]) -> Transaction {
        let reward = self.calculate_reward(block_height);

        let mut coinbase_script = self.build_coinbase_script(block_height);

        // Add merged mining data if enabled
        if self.merged_mining_enabled {
            coinbase_script.extend_from_slice(&self.create_merged_mining_script());
        }

        let coinbase_input = TxInput::new(
            Outpoint {
                txid: Hash::zero(),
                index: 0xFFFFFFFF,
            },
            coinbase_script,
        );

        let coinbase_output = TxOutput::new(reward, miner_address.to_vec());

        Transaction::new(vec![coinbase_input], vec![coinbase_output])
    }

    pub fn create_coinbase_with_merged_mining(
        &self,
        block_height: u64,
        miner_address: &[u8],
        merged_mining_data: &MergedMiningData,
    ) -> Transaction {
        let reward = self.calculate_reward(block_height);

        let mut coinbase_script = self.build_coinbase_script(block_height);

        // Add merged mining data
        coinbase_script.extend_from_slice(&self.create_merged_mining_script_with_data(merged_mining_data));

        let coinbase_input = TxInput::new(
            Outpoint {
                txid: Hash::zero(),
                index: 0xFFFFFFFF,
            },
            coinbase_script,
        );

        let coinbase_output = TxOutput::new(reward, miner_address.to_vec());

        Transaction::new(vec![coinbase_input], vec![coinbase_output])
    }

    fn build_coinbase_script(&self, block_height: u64) -> Vec<u8> {
        let mut script = Vec::new();

        // Push block height as script data
        let height_bytes = block_height.to_le_bytes();
        script.push(height_bytes.len() as u8);
        script.extend_from_slice(&height_bytes);

        // Add arbitrary data (can be used for extra nonce, miner identification, etc.)
        let arbitrary_data = b"JIO";
        script.push(arbitrary_data.len() as u8);
        script.extend_from_slice(arbitrary_data);

        script
    }

    fn create_merged_mining_script(&self) -> Vec<u8> {
        let mut script = Vec::new();

        // Placeholder for merged mining - in real implementation this would contain
        // auxiliary chain information and proofs
        let mm_tag = b"MM";
        script.push(mm_tag.len() as u8);
        script.extend_from_slice(mm_tag);

        script
    }

    fn create_merged_mining_script_with_data(&self, data: &MergedMiningData) -> Vec<u8> {
        let mut script = Vec::new();

        // Add merge mining tag
        let mm_tag = b"MM";
        script.push(mm_tag.len() as u8);
        script.extend_from_slice(mm_tag);

        // Add number of auxiliary proofs
        let proof_count = data.auxiliary_proofs.len() as u32;
        script.extend_from_slice(&proof_count.to_le_bytes());

        // Add each auxiliary proof
        for proof in &data.auxiliary_proofs {
            script.extend_from_slice(&proof.chain_id.to_le_bytes());
            script.extend_from_slice(&proof.hash.to_bytes());
            script.extend_from_slice(&proof.target.to_bytes());
        }

        // Add merge mining hash
        script.extend_from_slice(&data.merge_mining_hash.to_bytes());

        script
    }

    pub fn validate_coinbase(&self, tx: &Transaction, block_height: u64) -> Result<(), ConsensusError> {
        if !tx.is_coinbase() {
            return Err(ConsensusError::InvalidTransaction("Not a coinbase transaction".to_string()));
        }

        // Check that coinbase has exactly one input
        if tx.inputs.len() != 1 {
            return Err(ConsensusError::InvalidTransaction("Coinbase must have exactly one input".to_string()));
        }

        // Check input outpoint
        let input = &tx.inputs[0];
        if input.previous_outpoint.txid != Hash::zero() || input.previous_outpoint.index != 0xFFFFFFFF {
            return Err(ConsensusError::InvalidTransaction("Invalid coinbase input outpoint".to_string()));
        }

        // Validate coinbase script
        self.validate_coinbase_script(&input.signature_script, block_height)?;

        // Check reward amount
        let expected_reward = self.calculate_reward(block_height);
        let total_output: u64 = tx.outputs.iter().map(|output| output.value).sum();

        if total_output > expected_reward {
            return Err(ConsensusError::InvalidTransaction("Coinbase reward exceeds expected amount".to_string()));
        }

        Ok(())
    }

    pub fn validate_coinbase_with_merged_mining(
        &self,
        tx: &Transaction,
        block_height: u64,
        expected_merged_data: Option<&MergedMiningData>,
    ) -> Result<(), ConsensusError> {
        self.validate_coinbase(tx, block_height)?;

        let input = &tx.inputs[0];

        if let Some(expected_data) = expected_merged_data {
            // Validate merged mining data is present and correct
            if !self.validate_merged_mining_script(&input.signature_script, expected_data) {
                return Err(ConsensusError::InvalidTransaction("Invalid merged mining data in coinbase".to_string()));
            }
        } else if self.merged_mining_enabled {
            // If merged mining is enabled but no expected data provided, check for presence
            if !self.has_merged_mining_script(&input.signature_script) {
                return Err(ConsensusError::InvalidTransaction("Missing merged mining data in coinbase".to_string()));
            }
        }

        Ok(())
    }

    fn validate_coinbase_script(&self, script: &[u8], block_height: u64) -> Result<(), ConsensusError> {
        if script.is_empty() {
            return Err(ConsensusError::InvalidTransaction("Coinbase script cannot be empty".to_string()));
        }

        // Basic validation - ensure script contains block height
        let height_bytes = block_height.to_le_bytes();
        if !script.windows(height_bytes.len()).any(|window| window == height_bytes) {
            return Err(ConsensusError::InvalidTransaction("Coinbase script must contain block height".to_string()));
        }

        Ok(())
    }

    fn validate_merged_mining_script(&self, script: &[u8], expected_data: &MergedMiningData) -> bool {
        // Simplified validation - in real implementation would parse and verify auxiliary proofs
        let mm_tag = b"MM";
        script.windows(mm_tag.len()).any(|window| window == mm_tag)
    }

    fn has_merged_mining_script(&self, script: &[u8]) -> bool {
        let mm_tag = b"MM";
        script.windows(mm_tag.len()).any(|window| window == mm_tag)
    }

    pub fn validate_auxiliary_proof(&self, proof: &AuxiliaryProof) -> Result<(), ConsensusError> {
        // Validate that the auxiliary proof meets its target
        // In real implementation, this would verify the proof-of-work for the auxiliary chain
        // Compare hashes as big-endian byte arrays
        let hash_bytes = proof.hash.to_bytes();
        let target_bytes = proof.target.to_bytes();

        // Check if hash > target (in big-endian order); valid proof requires hash <= target
        if hash_bytes.cmp(&target_bytes) == std::cmp::Ordering::Greater {
            return Err(ConsensusError::InvalidBlock(
                format!("Auxiliary proof for chain {} does not meet target", proof.chain_id)
            ));
        }

        Ok(())
    }

    fn calculate_reward(&self, block_height: u64) -> u64 {
        let halvings = block_height / HALVING_INTERVAL;
        INITIAL_REWARD >> halvings.min(64) // Right shift for halvings, cap at 64 halvings
    }

    pub fn get_merged_mining_enabled(&self) -> bool {
        self.merged_mining_enabled
    }
}
