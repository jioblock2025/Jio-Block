use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Debug, Clone)]
pub struct MiningStats {
    pub hash_rate: f64, // Hashes per second
    pub blocks_found: u64,
    pub total_attempts: u64,
    pub uptime: Duration,
    pub start_time: Instant,
    pub is_mining: bool,
}

pub struct MiningMonitor {
    stats: Arc<Mutex<MiningStats>>,
}

impl MiningMonitor {
    pub fn new() -> Self {
        Self {
            stats: Arc::new(Mutex::new(MiningStats {
                hash_rate: 0.0,
                blocks_found: 0,
                total_attempts: 0,
                uptime: Duration::new(0, 0),
                start_time: Instant::now(),
                is_mining: false,
            })),
        }
    }

    pub async fn record_hash_attempt(&self) {
        let mut stats = self.stats.lock().await;
        stats.total_attempts += 1;
        self.update_hash_rate(&mut stats).await;
    }

    pub async fn record_block_found(&self) {
        let mut stats = self.stats.lock().await;
        stats.blocks_found += 1;
    }

    async fn update_hash_rate(&self, stats: &mut MiningStats) {
        let elapsed = stats.start_time.elapsed();
        if elapsed.as_secs() > 0 {
            stats.hash_rate = stats.total_attempts as f64 / elapsed.as_secs_f64();
        }
        stats.uptime = elapsed;
    }

    pub async fn get_stats(&self) -> MiningStats {
        let mut stats = self.stats.lock().await.clone();
        self.update_hash_rate(&mut stats).await;
        stats
    }

    pub async fn reset_stats(&self) {
        let mut stats = self.stats.lock().await;
        stats.hash_rate = 0.0;
        stats.blocks_found = 0;
        stats.total_attempts = 0;
        stats.start_time = Instant::now();
        stats.uptime = Duration::new(0, 0);
        stats.is_mining = false;
    }

    pub async fn set_mining_status(&self, is_mining: bool) {
        let mut stats = self.stats.lock().await;
        stats.is_mining = is_mining;
    }
}

impl Default for MiningMonitor {
    fn default() -> Self {
        Self::new()
    }
}
