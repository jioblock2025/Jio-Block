use jio_consensus_core::ConsensusError;
use jio_consensus_model::Transaction;

#[derive(Debug)]
pub struct MassCalculator {
    mass_per_tx_byte: u64,
    mass_per_script_pub_key_byte: u64,
    mass_per_sig_op: u64,
    max_tx_mass: u64,
    max_block_mass: u64,
}

impl MassCalculator {
    pub fn new(
        mass_per_tx_byte: u64,
        mass_per_script_pub_key_byte: u64,
        mass_per_sig_op: u64,
        max_tx_mass: u64,
        max_block_mass: u64,
    ) -> Self {
        Self {
            mass_per_tx_byte,
            mass_per_script_pub_key_byte,
            mass_per_sig_op,
            max_tx_mass,
            max_block_mass,
        }
    }

    pub fn calculate_transaction_mass(&self, tx: &Transaction) -> u64 {
        let mut mass = 0u64;

        // Base transaction mass
        mass += self.mass_per_tx_byte * self.estimate_tx_size(tx);

        // Mass for script public keys
        for output in &tx.outputs {
            mass += self.mass_per_script_pub_key_byte * output.script_public_key.len() as u64;
        }

        // Mass for signature operations
        mass += self.mass_per_sig_op * self.count_sig_ops(tx);

        mass
    }

    pub fn calculate_block_mass(&self, transactions: &[Transaction]) -> u64 {
        transactions.iter()
            .map(|tx| self.calculate_transaction_mass(tx))
            .sum()
    }

    pub fn select_transactions_by_mass(&self, transactions: &[&Transaction], max_mass: u64) -> Vec<Transaction> {
        let mut selected = Vec::new();
        let mut total_mass = 0u64;

        // Sort transactions by mass (smallest first for better packing)
        let mut sorted_txs: Vec<_> = transactions.iter().collect();
        sorted_txs.sort_by_key(|tx| self.calculate_transaction_mass(tx));

        for tx in sorted_txs {
            let tx_mass = self.calculate_transaction_mass(tx);
            if total_mass + tx_mass <= max_mass {
                selected.push((*tx).clone());
                total_mass += tx_mass;
            } else {
                break;
            }
        }

        selected
    }

    fn estimate_tx_size(&self, tx: &Transaction) -> u64 {
        // More accurate transaction size estimation
        let mut size = 4; // version
        size += self.varint_size(tx.inputs.len() as u64);
        size += tx.inputs.len() as u64 * 41; // inputs (outpoint + script + sequence)
        size += self.varint_size(tx.outputs.len() as u64);
        size += tx.outputs.len() as u64 * 9; // outputs (value + script varint)
        size += 4; // lock_time
        size += 8; // gas

        // Add actual script sizes
        for input in &tx.inputs {
            size += input.signature_script.len() as u64;
        }
        for output in &tx.outputs {
            size += self.varint_size(output.script_public_key.len() as u64);
            size += output.script_public_key.len() as u64;
        }

        size
    }

    fn varint_size(&self, value: u64) -> u64 {
        if value < 0xfd {
            1
        } else if value <= 0xffff {
            3
        } else if value <= 0xffffffff {
            5
        } else {
            9
        }
    }

    fn count_sig_ops(&self, tx: &Transaction) -> u64 {
        let mut sig_ops = 0u64;

        // Count signature operations in inputs
        for input in &tx.inputs {
            sig_ops += self.count_sig_ops_in_script(&input.signature_script);
        }

        // Count signature operations in outputs (P2SH, etc.)
        for output in &tx.outputs {
            sig_ops += self.count_sig_ops_in_script(&output.script_public_key);
        }

        sig_ops
    }

    fn count_sig_ops_in_script(&self, script: &[u8]) -> u64 {
        // More accurate signature operation counting
        let mut count = 0u64;
        let mut i = 0;

        while i < script.len() {
            let opcode = script[i];
            i += 1;

            match opcode {
                0xac => count += 1, // OP_CHECKSIG
                0xae => count += 20, // OP_CHECKMULTISIG (conservative estimate)
                0xa9 => { // OP_HASH160
                    if i < script.len() && script[i] == 0x14 { // P2PKH pattern
                        count += 1;
                        i += 20; // Skip the hash
                    }
                }
                0x00..=0x4e => { // Push data operations
                    let data_len = match opcode {
                        0x00..=0x4b => opcode as usize,
                        0x4c => { if i < script.len() { script[i] as usize } else { 0 } },
                        0x4d => { if i + 1 < script.len() { u16::from_le_bytes([script[i], script[i+1]]) as usize } else { 0 } },
                        0x4e => { if i + 3 < script.len() { u32::from_le_bytes([script[i], script[i+1], script[i+2], script[i+3]]) as usize } else { 0 } },
                        _ => 0,
                    };
                    i += data_len;
                }
                _ => {} // Other opcodes
            }
        }

        count
    }

    pub fn validate_block_mass(&self, transactions: &[Transaction], max_block_mass: Option<u64>) -> Result<(), ConsensusError> {
        let max_mass = max_block_mass.unwrap_or(self.max_block_mass);
        let block_mass = self.calculate_block_mass(transactions);

        if block_mass > max_mass {
            return Err(ConsensusError::InvalidBlock(
                format!("Block mass {} exceeds maximum {}", block_mass, max_mass)
            ));
        }

        Ok(())
    }

    pub fn validate_transaction_mass(&self, tx: &Transaction, max_tx_mass: Option<u64>) -> Result<(), ConsensusError> {
        let max_mass = max_tx_mass.unwrap_or(self.max_tx_mass);
        let tx_mass = self.calculate_transaction_mass(tx);

        if tx_mass > max_mass {
            return Err(ConsensusError::InvalidTransaction(
                format!("Transaction mass {} exceeds maximum {}", tx_mass, max_mass)
            ));
        }

        Ok(())
    }

    pub fn get_max_tx_mass(&self) -> u64 {
        self.max_tx_mass
    }

    pub fn get_max_block_mass(&self) -> u64 {
        self.max_block_mass
    }
}

impl Default for MassCalculator {
    fn default() -> Self {
        Self::new(1, 1, 100, 100_000, 500_000) // Default mass values with limits
    }
}
