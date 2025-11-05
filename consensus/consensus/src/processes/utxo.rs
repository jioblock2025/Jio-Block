use jio_consensus_core::ConsensusError;
use jio_consensus_model::UtxoEntry;
use jio_hashes::Hash;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct UtxoCommitment {
    pub root_hash: Hash,
    pub total_value: u64,
    pub count: u64,
}

pub struct UtxoManager {
    utxos: HashMap<Hash, UtxoEntry>,
}

impl UtxoManager {
    pub fn new() -> Self {
        Self {
            utxos: HashMap::new(),
        }
    }

    pub fn add_utxo(&mut self, utxo: UtxoEntry) {
        let txid = utxo.outpoint.txid.clone();
        self.utxos.insert(txid, utxo);
    }

    pub fn remove_utxo(&mut self, txid: &Hash) -> Option<UtxoEntry> {
        self.utxos.remove(txid)
    }

    pub fn get_utxo(&self, txid: &Hash) -> Option<&UtxoEntry> {
        self.utxos.get(txid)
    }

    pub fn calculate_commitment(&self) -> UtxoCommitment {
        if self.utxos.is_empty() {
            return UtxoCommitment {
                root_hash: Hash::zero(),
                total_value: 0,
                count: 0,
            };
        }

        // Sort UTXOs deterministically by outpoint (txid + index)
        let mut sorted_utxos: Vec<_> = self.utxos.values().collect();
        sorted_utxos.sort_by(|a, b| {
            a.outpoint.txid.to_bytes().cmp(&b.outpoint.txid.to_bytes())
                .then(a.outpoint.index.cmp(&b.outpoint.index))
        });

        // Calculate total value and count
        let total_value = sorted_utxos.iter().map(|utxo| utxo.output.value).sum();
        let count = sorted_utxos.len() as u64;

        // Build Merkle tree for commitment
        let root_hash = self.build_merkle_tree(&sorted_utxos);

        UtxoCommitment {
            root_hash,
            total_value,
            count,
        }
    }

    fn build_merkle_tree(&self, sorted_utxos: &[&UtxoEntry]) -> Hash {
        if sorted_utxos.is_empty() {
            return Hash::zero();
        }

        if sorted_utxos.len() == 1 {
            return self.hash_utxo(sorted_utxos[0]);
        }

        // Build bottom level hashes
        let mut level: Vec<Hash> = sorted_utxos.iter().map(|utxo| self.hash_utxo(utxo)).collect();

        // Build tree upwards
        while level.len() > 1 {
            let mut next_level = Vec::new();

            for chunk in level.chunks(2) {
                let left = &chunk[0];
                let right = if chunk.len() > 1 { &chunk[1] } else { left }; // Duplicate last hash if odd

                let mut combined = Vec::new();
                combined.extend_from_slice(&left.to_bytes());
                combined.extend_from_slice(&right.to_bytes());
                next_level.push(Hash::new(&combined));
            }

            level = next_level;
        }

        level[0].clone()
    }

    fn hash_utxo(&self, utxo: &UtxoEntry) -> Hash {
        let mut data = Vec::new();

        // Include outpoint
        data.extend_from_slice(&utxo.outpoint.txid.to_bytes());
        data.extend_from_slice(&utxo.outpoint.index.to_le_bytes());

        // Include output data
        data.extend_from_slice(&utxo.output.value.to_le_bytes());
        data.extend_from_slice(&utxo.output.script_public_key);

        // Include metadata for additional security
        data.extend_from_slice(&utxo.block_height.to_le_bytes());
        data.extend_from_slice(&(utxo.is_coinbase as u8).to_le_bytes());

        Hash::new(&data)
    }

    pub fn validate_commitment(&self, expected_commitment: &UtxoCommitment) -> Result<(), ConsensusError> {
        let actual_commitment = self.calculate_commitment();

        if actual_commitment.root_hash != expected_commitment.root_hash {
            return Err(ConsensusError::InvalidBlock(
                format!("UTXO commitment mismatch: expected {}, got {}",
                    expected_commitment.root_hash, actual_commitment.root_hash)
            ));
        }

        if actual_commitment.total_value != expected_commitment.total_value {
            return Err(ConsensusError::InvalidBlock(
                format!("UTXO total value mismatch: expected {}, got {}",
                    expected_commitment.total_value, actual_commitment.total_value)
            ));
        }

        if actual_commitment.count != expected_commitment.count {
            return Err(ConsensusError::InvalidBlock(
                format!("UTXO count mismatch: expected {}, got {}",
                    expected_commitment.count, actual_commitment.count)
            ));
        }

        Ok(())
    }

    pub fn get_commitment_hash(&self) -> Hash {
        self.calculate_commitment().root_hash
    }

    pub fn get_total_value(&self) -> u64 {
        self.calculate_commitment().total_value
    }

    pub fn len(&self) -> usize {
        self.utxos.len()
    }

    pub fn is_empty(&self) -> bool {
        self.utxos.is_empty()
    }
}
