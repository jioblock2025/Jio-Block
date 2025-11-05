use clap::{Parser, Subcommand};
use env_logger::Env;
use reqwest::Client;
use serde_json::json;
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(name = "jio-miner", version, about = "Control mining via RPC", long_about = None)]
struct Args {
    /// RPC server address (host:port)
    #[arg(long, default_value = "127.0.0.1:8080")]
    rpc: String,

    /// Request timeout in seconds
    #[arg(long, default_value_t = 10)]
    timeout: u64,

    /// Print raw JSON response
    #[arg(long, default_value_t = false)]
    json: bool,

    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    /// Start mining
    Start,
    /// Stop mining
    Stop,
    /// Show mining statistics
    Stats,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
    let args = Args::parse();
    let url = format!("http://{}/rpc", args.rpc);
    let client = Client::builder()
        .timeout(Duration::from_secs(args.timeout))
        .build()?;

    let (method, params) = match args.cmd {
        Cmd::Start => ("start_mining", json!(null)),
        Cmd::Stop => ("stop_mining", json!(null)),
        Cmd::Stats => ("get_mining_stats", json!(null)),
    };

    let req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": method,
        "params": params,
    });

    let resp = client.post(url).json(&req).send().await?;
    let status = resp.status();
    let body = resp.text().await?;

    if args.json {
        println!("{}", body);
        return Ok(());
    }

    if !status.is_success() {
        eprintln!("RPC HTTP error: {}", status);
        eprintln!("{}", body);
        std::process::exit(1);
    }

    let v: serde_json::Value = serde_json::from_str(&body).unwrap_or_else(|_| json!({"raw": body}));
    if let Some(err) = v.get("error") {
        eprintln!("RPC error: {} - {}", err.get("code").unwrap_or(&json!(0)), err.get("message").unwrap_or(&json!("unknown")));
        std::process::exit(1);
    }

    match method {
        "start_mining" => println!("Mining started."),
        "stop_mining" => println!("Mining stopped."),
        "get_mining_stats" => {
            let result = v.get("result").cloned().unwrap_or(json!({}));
            println!("Mining stats:");
            println!("  Hash rate   : {}", result.get("hash_rate").unwrap_or(&json!(0)));
            println!("  Blocks found: {}", result.get("blocks_found").unwrap_or(&json!(0)));
            println!("  Active      : {}", result.get("is_mining").unwrap_or(&json!(false)));
        }
        _ => println!("{}", body),
    }

    Ok(())
}
