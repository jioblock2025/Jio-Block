use jio_consensus_core::ConsensusError;
use jio_math::{Uint256, Difficulty};
use jio_hashes::Hash;
use std::collections::VecDeque;

#[derive(Debug)]
pub struct DifficultyManager {
    window_size: usize,
    target_time_per_block: u64,
    recent_blocks: VecDeque<(Hash, u64)>, // (block_hash, timestamp)
}

impl DifficultyManager {
    pub fn new(window_size: usize, target_time_per_block: u64) -> Self {
        Self {
            window_size,
            target_time_per_block,
            recent_blocks: VecDeque::new(),
        }
    }

    pub fn add_block(&mut self, block_hash: Hash, timestamp: u64) {
        self.recent_blocks.push_back((block_hash, timestamp));

        // Keep only the most recent blocks
        while self.recent_blocks.len() > self.window_size {
            self.recent_blocks.pop_front();
        }
    }

    pub fn calculate_new_difficulty(&self, current_difficulty: &Difficulty) -> Result<Difficulty, ConsensusError> {
        if self.recent_blocks.len() < 2 {
            return Ok(current_difficulty.clone());
        }

        // Calculate average time between blocks
        let mut total_time = 0u64;
        let mut count = 0usize;

        let blocks: Vec<_> = self.recent_blocks.iter().collect();
        for i in 1..blocks.len() {
            let time_diff = blocks[i].1.saturating_sub(blocks[i - 1].1);
            if time_diff > 0 {
                total_time += time_diff;
                count += 1;
            }
        }

        if count == 0 {
            return Ok(current_difficulty.clone());
        }

        let _average_time = total_time / count as u64;

        // Calculate adjustment factor
        let target_time = self.target_time_per_block * (count as u64);
        let adjustment_factor = target_time as f64 / total_time as f64;

        // Clamp adjustment factor to prevent extreme changes
        let clamped_factor = adjustment_factor.max(0.25).min(4.0);

        // Calculate new target
        let current_target = current_difficulty.target.clone();
        let new_target_float = current_target.to_f64() / clamped_factor;
        let new_target = Uint256::from_f64(new_target_float).map_err(|_| ConsensusError::InvalidBlock("Invalid target calculation".to_string()))?;

        // Ensure target is within bounds
        let max_target = Difficulty::max_target();
        let min_target = Difficulty::min_target();

        let clamped_target = if new_target > max_target {
            max_target
        } else if new_target < min_target {
            min_target
        } else {
            new_target
        };

        Ok(Difficulty::from_target_u64(clamped_target.to_f64() as u64))
    }

    pub fn get_recent_blocks(&self) -> &VecDeque<(Hash, u64)> {
        &self.recent_blocks
    }
}
