use clap::Parser;
use env_logger::Env;
use jio_node::config::NodeConfig;
use jio_node::node::Node;
use tokio::signal;

#[derive(Parser, Debug)]
#[command(name = "jio-node", version, about = "Run the Jio full node", long_about = None)]
struct Args {
    /// Path to node config TOML
    #[arg(long, value_name = "FILE")]
    config: Option<String>,

    /// Override RPC bind address (host:port)
    #[arg(long, value_name = "ADDR")]
    rpc_bind: Option<String>,

    /// Override P2P bind address (host:port)
    #[arg(long, value_name = "ADDR")]
    p2p_bind: Option<String>,

    /// Enable mining
    #[arg(long, default_value_t = false)]
    mining: bool,

    /// Mining address (for coinbase rewards)
    #[arg(long, value_name = "ADDRESS")]
    mining_address: Option<String>,

    /// Data directory
    #[arg(long, value_name = "DIR")]
    data_dir: Option<String>,

    /// Log level (error, warn, info, debug, trace)
    #[arg(long, default_value = "info")]
    log: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging early
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();

    let args = Args::parse();

    // Load config
    let mut config = if let Some(path) = args.config {
        NodeConfig::from_file(path)?
    } else {
        NodeConfig::default()
    };

    // Apply overrides
    if let Some(dir) = args.data_dir { config.data_dir = dir; }
    if let Some(rpc) = args.rpc_bind { config.rpc_bind_address = rpc; }
    if let Some(p2p) = args.p2p_bind { config.p2p_bind_address = p2p; }
    if args.mining { config.mining_enabled = true; }
    if let Some(addr) = args.mining_address { config.mining_address = addr; }

    // Ensure data dir exists
    std::fs::create_dir_all(&config.data_dir)?;

    println!("Starting Jio Node with:");
    println!("  Data dir       : {}", config.data_dir);
    println!("  RPC bind       : {}", config.rpc_bind_address);
    println!("  P2P bind       : {}", config.p2p_bind_address);
    println!("  Mining enabled : {}", config.mining_enabled);
    if config.mining_enabled { println!("  Mining address : {}", config.mining_address); }

    let mut node = Node::new(config.clone()).await?;
    node.start().await?;

    println!("Node running. Press Ctrl+C to stop.");
    signal::ctrl_c().await?;

    println!("Stopping node...");
    node.stop().await?;
    println!("Node stopped.");
    Ok(())
}
