use clap::{Parser, Subcommand};
use env_logger::Env;
use reqwest::Client;
use serde_json::json;
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(name = "jio-wallet", version, about = "Wallet RPC client", long_about = None)]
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
    /// Get total wallet balance
    Balance,
    /// Generate a new address
    NewAddress,
    /// Send a raw transaction hex string
    SendRaw { tx_hex: String },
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
        Cmd::Balance => ("get_balance", json!(null)),
        Cmd::NewAddress => ("get_new_address", json!(null)),
        Cmd::SendRaw { tx_hex } => ("send_raw_transaction", json!(tx_hex)),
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
        "get_balance" => {
            let result = v.get("result").cloned().unwrap_or(json!(0));
            println!("Balance: {}", result);
        }
        "get_new_address" => {
            let result = v.get("result").cloned().unwrap_or(json!(""));
            println!("New address: {}", result);
        }
        "send_raw_transaction" => {
            let result = v.get("result").cloned().unwrap_or(json!(""));
            println!("Transaction sent: {}", result);
        }
        _ => println!("{}", body),
    }

    Ok(())
}
