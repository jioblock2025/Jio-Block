use jio_hashes::Hash;

#[derive(Debug, Clone)]
pub struct Message {
    pub command: String,
    pub payload: Vec<u8>,
}

impl Message {
    pub fn new(command: String, payload: Vec<u8>) -> Self {
        Self { command, payload }
    }

    pub fn checksum(&self) -> Hash {
        // Use blake3 to compute a simple checksum of the payload
        let digest = blake3::hash(&self.payload);
        let bytes: [u8; 32] = *digest.as_bytes();
        jio_hashes::Hash::from_bytes(&bytes)
    }

    pub fn serialize(&self) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(&(self.command.len() as u32).to_le_bytes());
        data.extend_from_slice(self.command.as_bytes());
        data.extend_from_slice(&(self.payload.len() as u32).to_le_bytes());
        data.extend_from_slice(&self.payload);
        data
    }

    pub fn deserialize(data: &[u8]) -> Result<Self, String> {
        if data.len() < 8 {
            return Err("Message too short".to_string());
        }

        let cmd_len = u32::from_le_bytes(data[0..4].try_into().unwrap()) as usize;
        if data.len() < 8 + cmd_len {
            return Err("Invalid command length".to_string());
        }

        let command = String::from_utf8(data[4..4 + cmd_len].to_vec())
            .map_err(|e| format!("Invalid command: {}", e))?;

        let payload_len =
            u32::from_le_bytes(data[4 + cmd_len..8 + cmd_len].try_into().unwrap()) as usize;
        if data.len() < 8 + cmd_len + payload_len {
            return Err("Invalid payload length".to_string());
        }

        let payload = data[8 + cmd_len..8 + cmd_len + payload_len].to_vec();

        Ok(Self { command, payload })
    }
}
