use criterion::{criterion_group, criterion_main, Criterion, black_box};
use std::sync::Arc;

fn bench_block_validation(c: &mut Criterion) {
    c.bench_function("pipeline_validate_block_synthetic", |b| {
        b.to_async(tokio::runtime::Runtime::new().unwrap()).iter(|| async {
            // Minimal synthetic setup; replace with proper builders as code evolves
            let temp_dir = tempfile::TempDir::new().unwrap();
            let database = Arc::new(jio_database::Database::open(temp_dir.path()).unwrap());
            let p2p_hub = Arc::new(jio_p2p::Hub::new(10).0);
            let config = jio_consensus_core::Config {
                network: jio_consensus_core::config::NetworkConfig { listen_address: "127.0.0.1:0".into(), max_peers: 10 },
                consensus: jio_consensus_core::config::ConsensusConfig { target_block_time: 600, max_block_mass: 500_000, ghostdag_k: 18, pruning_depth: 1000, finality_depth: 100 },
                mining: jio_consensus_core::config::MiningConfig { target_difficulty: 1, reward_per_block: 500, halving_interval: 1_262_304 },
                storage: jio_consensus_core::config::StorageConfig { cache_size: 128 * 1024 * 1024 },
            };
            let consensus = jio_consensus::ConsensusManager::new(config, database, p2p_hub);
            let pipeline = jio_consensus::pipeline::Pipeline::new(&consensus.get_config());

            // Create an obviously invalid block to exercise code path
            let block = Arc::new(jio_consensus_model::Block { header: jio_consensus_model::BlockHeader { version: 1, parents: vec![], hash_merkle_root: jio_hashes::Hash::zero(), accepted_id_merkle_root: jio_hashes::Hash::zero(), utxo_commitment: jio_hashes::Hash::zero(), timestamp: 1, bits: 0x1d00ffff, nonce: 0, daa_score: 0, blue_work: jio_math::Uint256::zero(), blue_score: 0, pruning_point: jio_hashes::Hash::zero() }, transactions: vec![] });

            let _ = black_box(pipeline.validate_block(&block, &consensus).await);
        })
    });
}

criterion_group!(benches, bench_block_validation);
criterion_main!(benches);


