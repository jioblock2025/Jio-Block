use crate::core::Peer;
use std::sync::Arc;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HandshakeMessage {
    pub protocol_version: u32,
    pub network_id: String,
    pub user_agent: String,
    pub timestamp: u64,
}

impl HandshakeMessage {
    pub fn new(network_id: String, user_agent: String) -> Self {
        Self {
            protocol_version: 1,
            network_id,
            user_agent,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }
}

pub struct HandshakeFlow;

impl HandshakeFlow {
    pub fn new() -> Self {
        Self
    }

    pub async fn perform_handshake(&self, peer: &Arc<Peer>) -> Result<(), String> {
        // Send handshake message
        let handshake = HandshakeMessage::new(
            "jio-mainnet".to_string(),
            "jio-node/0.1.0".to_string(),
        );

        let message_data = serde_json::to_vec(&handshake)
            .map_err(|e| format!("Failed to serialize handshake: {}", e))?;

        peer.send_message(message_data)
            .map_err(|e| format!("Failed to send handshake: {}", e))?;

        // In a real implementation, wait for response and validate
        // For now, assume handshake succeeds
        Ok(())
    }

    pub fn validate_handshake(&self, message: &HandshakeMessage) -> Result<(), String> {
        if message.protocol_version != 1 {
            return Err(format!("Unsupported protocol version: {}", message.protocol_version));
        }

        if message.network_id != "jio-mainnet" {
            return Err(format!("Network mismatch: {}", message.network_id));
        }

        // Check timestamp is reasonable (within 24 hours)
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        if message.timestamp > now + 86400 || message.timestamp < now - 86400 {
            return Err("Handshake timestamp out of range".to_string());
        }

        Ok(())
    }
}
