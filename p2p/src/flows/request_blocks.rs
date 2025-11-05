use jio_hashes::Hash;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BlocksRequest {
    pub hashes: Vec<Hash>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct BlocksResponse {
    pub blocks: Vec<jio_consensus_model::Block>,
}

pub struct BlocksFlow;

impl BlocksFlow {
    pub fn new() -> Self {
        Self
    }

    pub fn create_request(&self, block_hashes: &[Hash]) -> BlocksRequest {
        BlocksRequest {
            hashes: block_hashes.to_vec(),
        }
    }

    pub fn process_request(&self, _request: &BlocksRequest) -> BlocksResponse {
        // In a real implementation, this would query the database for blocks
        // For now, return empty response
        BlocksResponse { blocks: Vec::new() }
    }

    pub fn validate_blocks(&self, blocks: &[jio_consensus_model::Block]) -> Result<(), String> {
        for block in blocks {
            // Basic validation
            if block.transactions.is_empty() {
                return Err("Block has no transactions".to_string());
            }

            // Check coinbase transaction
            let coinbase = &block.transactions[0];
            if !coinbase.is_coinbase() {
                return Err("First transaction is not coinbase".to_string());
            }
        }

        Ok(())
    }
}
