use jio_hashes::Hash;
use jio_consensus_model::{Block, Transaction};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum ProtocolMessage {
    Handshake { version: u32, network: String },
    GetHeaders { locator: Vec<Hash>, stop: Option<Hash> },
    Headers { headers: Vec<jio_consensus_model::BlockHeader> },
    GetBlocks { hashes: Vec<Hash> },
    Blocks { blocks: Vec<Block> },
    GetData { hashes: Vec<Hash> },
    Tx(Transaction),
    Block(Block),
    Ping { nonce: u64 },
    Pong { nonce: u64 },
}

impl ProtocolMessage {
    pub fn command(&self) -> &'static str {
        match self {
            ProtocolMessage::Handshake { .. } => "handshake",
            ProtocolMessage::GetHeaders { .. } => "getheaders",
            ProtocolMessage::Headers { .. } => "headers",
            ProtocolMessage::GetBlocks { .. } => "getblocks",
            ProtocolMessage::Blocks { .. } => "blocks",
            ProtocolMessage::GetData { .. } => "getdata",
            ProtocolMessage::Tx(_) => "tx",
            ProtocolMessage::Block(_) => "block",
            ProtocolMessage::Ping { .. } => "ping",
            ProtocolMessage::Pong { .. } => "pong",
        }
    }

    pub fn serialize(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(self).map_err(|e| format!("Serialization error: {}", e))
    }

    pub fn deserialize(data: &[u8]) -> Result<Self, String> {
        serde_json::from_slice(data).map_err(|e| format!("Deserialization error: {}", e))
    }
}
