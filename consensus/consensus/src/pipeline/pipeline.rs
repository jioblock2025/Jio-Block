use jio_consensus_core::{ConsensusError, Config};
use jio_consensus_model::Block;
use jio_math::Difficulty;
use std::sync::Arc;

use super::block_validator::BlockValidator;
use super::body_processor::BodyProcessor;
use super::header_processor::HeaderProcessor;
use crate::ConsensusManager;
use tracing::{info_span, instrument};

pub struct Pipeline {
    pub block_validator: BlockValidator,
    pub body_processor: BodyProcessor,
    pub header_processor: HeaderProcessor,
}

impl Pipeline {
    pub fn new(config: &Config) -> Self {
        // Use network-configured target difficulty for the initial header validation context
        let compact = (config.mining.target_difficulty as u32).clamp(1, u32::MAX);
        let difficulty = Difficulty::from_compact(compact);
        Self {
            block_validator: BlockValidator::new(),
            body_processor: BodyProcessor::new(),
            header_processor: HeaderProcessor::new(difficulty),
        }
    }

    #[instrument(skip(self, block, consensus_manager), name = "pipeline.validate_block")]
    pub async fn validate_block(
        &self,
        block: &Arc<Block>,
        consensus_manager: &ConsensusManager,
    ) -> Result<(), ConsensusError> {
        // Process header first
        {
            let span = info_span!("pipeline.process_header");
            let _guard = span.entered();
            drop(_guard); // Drop before await to ensure Send
            self.header_processor.process_header(&block.header).await?;
        }

        // Validate block body
        {
            let span = info_span!("pipeline.process_body");
            let _guard = span.entered();
            drop(_guard); // Drop before await to ensure Send
            self.body_processor.process_body(block).await?;
        }

        // Full block validation
        {
            let span = info_span!("pipeline.block_validator");
            let _guard = span.entered();
            drop(_guard); // Drop before await to ensure Send
            self.block_validator
                .validate_block(block, consensus_manager)
                .await?;
        }

        Ok(())
    }
}
