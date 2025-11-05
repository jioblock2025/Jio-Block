use crate::UtxoEntry;
use jio_hashes::Hash;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub version: u32,
    pub inputs: Vec<TxInput>,
    pub outputs: Vec<TxOutput>,
    pub lock_time: u64,
    pub gas: u64, // For potential future smart contracts
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxInput {
    pub previous_outpoint: Outpoint,
    pub signature_script: Vec<u8>,
    pub sequence: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxOutput {
    pub value: u64,
    pub script_public_key: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Outpoint {
    pub txid: Hash,
    pub index: u32,
}

impl Transaction {
    pub fn new(inputs: Vec<TxInput>, outputs: Vec<TxOutput>) -> Self {
        Self {
            version: 1,
            inputs,
            outputs,
            lock_time: 0,
            gas: 0,
        }
    }

    pub fn txid(&self) -> Hash {
        let serialized = bincode::serialize(self).unwrap();
        Hash::new(&serialized)
    }

    pub fn is_coinbase(&self) -> bool {
        self.inputs.len() == 1 && self.inputs[0].previous_outpoint.txid == Hash::new(&[])
    }

    pub fn total_input_value(&self, get_utxo: impl Fn(&Outpoint) -> Option<UtxoEntry>) -> u64 {
        self.inputs
            .iter()
            .filter_map(|input| get_utxo(&input.previous_outpoint))
            .map(|utxo| utxo.output.value)
            .sum()
    }

    pub fn total_output_value(&self) -> u64 {
        self.outputs.iter().map(|output| output.value).sum()
    }

    pub fn fee(&self, get_utxo: impl Fn(&Outpoint) -> Option<UtxoEntry>) -> i64 {
        self.total_input_value(get_utxo) as i64 - self.total_output_value() as i64
    }
}

impl TxInput {
    pub fn new(previous_outpoint: Outpoint, signature_script: Vec<u8>) -> Self {
        Self {
            previous_outpoint,
            signature_script,
            sequence: 0xFFFFFFFF,
        }
    }
}

impl TxOutput {
    pub fn new(value: u64, script_public_key: Vec<u8>) -> Self {
        Self {
            value,
            script_public_key,
        }
    }

    pub fn is_pay_to_pubkey_hash(&self) -> bool {
        self.script_public_key.len() == 25 &&
        self.script_public_key[0] == 0x76 && // OP_DUP
        self.script_public_key[1] == 0xA9 && // OP_HASH160
        self.script_public_key[2] == 0x14 && // Push 20 bytes
        self.script_public_key[23] == 0x88 && // OP_EQUALVERIFY
        self.script_public_key[24] == 0xAC // OP_CHECKSIG
    }
}
