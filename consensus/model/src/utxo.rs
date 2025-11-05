use jio_hashes::Hash;
use crate::{TxOutput, Outpoint};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UtxoEntry {
    pub outpoint: Outpoint,
    pub output: TxOutput,
    pub block_height: u64,
    pub is_coinbase: bool,
}

impl UtxoEntry {
    pub fn new(outpoint: Outpoint, output: TxOutput, block_height: u64, is_coinbase: bool) -> Self {
        Self {
            outpoint,
            output,
            block_height,
            is_coinbase,
        }
    }

    pub fn key(&self) -> Vec<u8> {
        let mut key = Vec::new();
        key.extend_from_slice(&self.outpoint.txid.to_bytes());
        key.extend_from_slice(&self.outpoint.index.to_le_bytes());
        key
    }

    pub fn from_key_value(key: &[u8], value: &[u8]) -> Result<Self, Box<dyn std::error::Error>> {
        if key.len() != 36 { // 32 bytes hash + 4 bytes index
            return Err("Invalid UTXO key length".into());
        }

        let txid = Hash::from_bytes(key[0..32].try_into()?);
        let index = u32::from_le_bytes(key[32..36].try_into()?);

        let entry: UtxoEntry = bincode::deserialize(value)?;
        if entry.outpoint.txid != txid || entry.outpoint.index != index {
            return Err("UTXO key/value mismatch".into());
        }

        Ok(entry)
    }
}
