use jio_hashes::Hash;
use jio_math::Uint256;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockHeader {
    pub version: u32,
    pub parents: Vec<Hash>,
    pub hash_merkle_root: Hash,
    pub accepted_id_merkle_root: Hash,
    pub utxo_commitment: Hash,
    pub timestamp: u64,
    pub bits: u32, // Difficulty target in compact form
    pub nonce: u64,
    pub daa_score: u64,     // Difficulty adjustment algorithm score
    pub blue_score: u64,    // GHOSTDAG blue score
    pub blue_work: Uint256, // Accumulated blue work
    pub pruning_point: Hash,
}

impl BlockHeader {
    pub fn new(
        parents: Vec<Hash>,
        hash_merkle_root: Hash,
        accepted_id_merkle_root: Hash,
        utxo_commitment: Hash,
        bits: u32,
        daa_score: u64,
        blue_score: u64,
        blue_work: Uint256,
        pruning_point: Hash,
    ) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Self {
            version: 1,
            parents,
            hash_merkle_root,
            accepted_id_merkle_root,
            utxo_commitment,
            timestamp,
            bits,
            nonce: 0,
            daa_score,
            blue_score,
            blue_work,
            pruning_point,
        }
    }

    pub fn hash(&self) -> Hash {
        let serialized = bincode::serialize(self).unwrap();
        Hash::new(&serialized)
    }

    pub fn pow_hash(&self) -> Hash {
        let mut data = Vec::new();
        data.extend_from_slice(&self.version.to_le_bytes());
        for parent in &self.parents {
            data.extend_from_slice(&parent.to_bytes());
        }
        data.extend_from_slice(&self.hash_merkle_root.to_bytes());
        data.extend_from_slice(&self.accepted_id_merkle_root.to_bytes());
        data.extend_from_slice(&self.utxo_commitment.to_bytes());
        data.extend_from_slice(&self.timestamp.to_le_bytes());
        data.extend_from_slice(&self.bits.to_le_bytes());
        data.extend_from_slice(&self.nonce.to_le_bytes());
        data.extend_from_slice(&self.daa_score.to_le_bytes());
        data.extend_from_slice(&self.blue_score.to_le_bytes());
        data.extend_from_slice(&self.blue_work.to_bytes_be());
        data.extend_from_slice(&self.pruning_point.to_bytes());

        jio_hashes::pow::heavy_hash(&data)
    }

    pub fn set_nonce(&mut self, nonce: u64) {
        self.nonce = nonce;
    }

    pub fn increment_nonce(&mut self) {
        self.nonce = self.nonce.wrapping_add(1);
    }
}
