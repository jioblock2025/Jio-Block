//! Jio Full Node CLI
//!
//! Command-line interface for running a Jio blockchain full node.

use clap::Parser;
use jio_node::{Node, NodeConfig};
use log::info;
use std::fs;
use tokio::signal;

#[derive(Parser)]
#[command(name = "jio-node")]
#[command(about = "Jio blockchain full node")]
struct Args {
    /// Path to configuration file
    #[arg(short, long, default_value = "node.toml")]
    config: String,

    /// Data directory
    #[arg(short, long, default_value = "./data")]
    data_dir: String,

    /// RPC bind address
    #[arg(long, default_value = "127.0.0.1:8080")]
    rpc_bind: String,

    /// P2P bind address
    #[arg(long, default_value = "0.0.0.0:8333")]
    p2p_bind: String,

    /// Enable mining
    #[arg(long)]
    mining: bool,

    /// Verbose logging
    #[arg(short, long)]
    verbose: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Initialize logging
    let log_level = if args.verbose { "debug" } else { "info" };
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(log_level)).init();

    info!("Starting Jio full node...");

    // Load or create configuration
    let config_path = &args.config;
    let config = if fs::metadata(config_path).is_ok() {
        info!("Loading configuration from {}", config_path);
        NodeConfig::from_file(config_path)?
    } else {
        info!("Creating default configuration at {}", config_path);
        let default_config = NodeConfig::default();
        default_config.save_to_file(config_path)?;
        default_config
    };

    // Override config with CLI args
    let mut config = config;
    config.data_dir = args.data_dir;
    config.rpc_bind_address = args.rpc_bind;
    config.p2p_bind_address = args.p2p_bind;
    config.mining_enabled = args.mining;

    // Create and start the node
    let mut node = Node::new(config).await?;
    node.start().await?;

    info!("Jio node started successfully");
    info!("RPC server listening on {}", node.rpc_bind_address());
    info!("P2P server listening on {}", node.p2p_bind_address());

    // Wait for shutdown signal
    signal::ctrl_c().await?;
    info!("Received shutdown signal, stopping node...");

    node.stop().await?;
    info!("Jio node stopped");

    Ok(())
}
