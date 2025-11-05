//! RPC server implementation

use jio_consensus::ConsensusManager;
use jio_consensus_core::ConsensusApi;
use jio_mining::manager::MiningManager;
use jio_wallet::Wallet;
use log::info;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock as AsyncRwLock;
use warp::Filter;
use metrics_exporter_prometheus::PrometheusBuilder;
use std::sync::Mutex;

/// RPC server for handling external API requests
pub struct RpcServer {
    consensus: Arc<AsyncRwLock<Arc<ConsensusManager>>>,
    mining_manager: Arc<RwLock<Option<Arc<MiningManager>>>>,
    wallet: Arc<RwLock<Wallet<Arc<ConsensusManager>>>>,
    bind_address: String,
    server_handle: Option<tokio::task::JoinHandle<()>>,
}

#[derive(Debug, Serialize, Deserialize)]
struct RpcRequest {
    jsonrpc: String,
    id: serde_json::Value,
    method: String,
    params: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize)]
struct RpcResponse {
    jsonrpc: String,
    id: serde_json::Value,
    result: Option<serde_json::Value>,
    error: Option<RpcError>,
}

#[derive(Debug, Serialize, Deserialize)]
struct RpcError {
    code: i32,
    message: String,
}

impl RpcServer {
    /// Create a new RPC server
    pub fn new(
        consensus: Arc<AsyncRwLock<Arc<ConsensusManager>>>,
        mining_manager: Arc<RwLock<Option<Arc<MiningManager>>>>,
        wallet: Arc<RwLock<Wallet<Arc<ConsensusManager>>>>,
        bind_address: String,
    ) -> Self {
        Self {
            consensus,
            mining_manager,
            wallet,
            bind_address,
            server_handle: None,
        }
    }

    /// Start the RPC server
    pub async fn start(mut self) -> Result<RpcServer, Box<dyn std::error::Error>> {
        info!("Starting RPC server on {}", self.bind_address);

        let consensus = self.consensus.clone();
        let mining_manager = self.mining_manager.clone();
        let wallet = self.wallet.clone();

        // Install Prometheus recorder for metrics
        let prometheus = PrometheusBuilder::new().install_recorder()?;

        // Create RPC routes
        let rpc_route = warp::post()
            .and(warp::path("rpc"))
            .and(warp::body::json())
            .and_then(move |request: RpcRequest| {
                let consensus = consensus.clone();
                let mining_manager = mining_manager.clone();
                let wallet = wallet.clone();

                async move {
                    Self::handle_request(request, consensus, mining_manager, wallet).await
                }
            });

        // Metrics endpoint
        let metrics_handle = prometheus.clone();
        let metrics_route = warp::get()
            .and(warp::path("metrics"))
            .map(move || {
                let body = metrics_handle.render();
                warp::reply::with_header(body, "Content-Type", "text/plain; version=0.0.4")
            });

        // Health endpoint
        let health_route = warp::get()
            .and(warp::path("health"))
            .map(|| warp::reply::json(&serde_json::json!({ "status": "ok" })));

        let server_handle = tokio::spawn(async move {
            let addr: std::net::SocketAddr = self
                .bind_address
                .parse()
                .unwrap_or_else(|_| "127.0.0.1:8080".parse().unwrap());
            let routes = rpc_route.or(metrics_route).or(health_route);
            warp::serve(routes).run(addr).await;
        });

        self.server_handle = Some(server_handle);
        info!("RPC server started");
        Ok(self)
    }

    /// Stop the RPC server
    pub async fn stop(self) -> Result<(), Box<dyn std::error::Error>> {
        if let Some(handle) = self.server_handle {
            handle.abort();
            info!("RPC server stopped");
        }
        Ok(())
    }

    /// Handle an RPC request
    async fn handle_request(
        request: RpcRequest,
        consensus: Arc<AsyncRwLock<Arc<ConsensusManager>>>,
        mining_manager: Arc<RwLock<Option<Arc<MiningManager>>>>,
        wallet: Arc<RwLock<Wallet<Arc<ConsensusManager>>>>,
    ) -> Result<impl warp::Reply, warp::Rejection> {
        let consensus_clone = consensus.clone();
        let mining_manager_clone = mining_manager.clone();
        let wallet_clone = wallet.clone();
        let id = request.id.clone();
        let response = match request.method.as_str() {
            "get_block_count" => Self::get_block_count(id, consensus_clone).await,
            "get_block_hash" => Self::get_block_hash(id, request.params, consensus_clone).await,
            "get_block" => Self::get_block(id, request.params, consensus_clone).await,
            "get_block_template" => Self::get_block_template(id, consensus_clone).await,
            "submit_block" => Self::submit_block(id, request.params, consensus_clone).await,
            "get_mempool_info" => Self::get_mempool_info(id, consensus_clone).await,
            "get_raw_transaction" => {
                Self::get_raw_transaction(id, request.params, consensus_clone).await
            }
            "send_raw_transaction" => {
                Self::send_raw_transaction(id, request.params, consensus_clone).await
            }
            "get_balance" => Self::get_balance(id, wallet_clone).await,
            "get_new_address" => Self::get_new_address(id, wallet_clone).await,
            "start_mining" => Self::start_mining(id, mining_manager_clone).await,
            "stop_mining" => Self::stop_mining(id, mining_manager_clone).await,
            "get_mining_stats" => Self::get_mining_stats(id, mining_manager_clone).await,
            _ => RpcResponse {
                jsonrpc: "2.0".to_string(),
                id: id,
                result: None,
                error: Some(RpcError {
                    code: -32601,
                    message: "Method not found".to_string(),
                }),
            },
        };

        Ok(warp::reply::json(&response))
    }

    async fn get_block_count(id: serde_json::Value, consensus: Arc<AsyncRwLock<Arc<ConsensusManager>>>) -> RpcResponse {
        let consensus = consensus.read().await;
        let tips = consensus.get_tips().await;
        RpcResponse { jsonrpc: "2.0".to_string(), id, result: Some(serde_json::json!(tips.len() as u64)), error: None }
    }

    async fn get_block_hash(
        id: serde_json::Value,
        _params: serde_json::Value,
        consensus: Arc<AsyncRwLock<Arc<ConsensusManager>>>,
    ) -> RpcResponse {
        let consensus = consensus.read().await;
        let tips = consensus.get_tips().await;
        match tips.get(0) {
            Some(h) => RpcResponse { jsonrpc: "2.0".to_string(), id, result: Some(serde_json::json!(hex::encode(h.to_bytes()))), error: None },
            None => RpcResponse { jsonrpc: "2.0".to_string(), id, result: None, error: Some(RpcError { code: -32000, message: "No tips available".to_string() }) },
        }
    }

    async fn get_block(
        id: serde_json::Value,
        params: serde_json::Value,
        consensus: Arc<AsyncRwLock<Arc<ConsensusManager>>>,
    ) -> RpcResponse {
        let hash_hex = match params.as_str() {
            Some(s) => s,
            None => {
                return RpcResponse { jsonrpc: "2.0".to_string(), id, result: None, error: Some(RpcError { code: -32602, message: "Expected hex hash string".to_string() }) };
            }
        };
        let hash_bytes = match hex::decode(hash_hex) {
            Ok(b) => b,
            Err(_) => {
                return RpcResponse { jsonrpc: "2.0".to_string(), id, result: None, error: Some(RpcError { code: -32700, message: "Invalid hex data".to_string() }) };
            }
        };
        let hash = jio_hashes::Hash::from_bytes(&hash_bytes);
        let consensus = consensus.read().await;
        match consensus.get_block(&hash).await {
            Some(block) => {
                let ser = bincode::serialize(&*block).unwrap_or_default();
                RpcResponse { jsonrpc: "2.0".to_string(), id, result: Some(serde_json::json!(hex::encode(ser))), error: None }
            }
            None => RpcResponse { jsonrpc: "2.0".to_string(), id, result: None, error: Some(RpcError { code: -32000, message: "Block not found".to_string() }) }
        }
    }

    async fn get_block_template(id: serde_json::Value, consensus: Arc<AsyncRwLock<Arc<ConsensusManager>>>) -> RpcResponse {
        let consensus = consensus.read().await;
        match consensus.get_block_template().await {
            Ok(template) => RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(serde_json::json!(hex::encode(template))),
                error: None,
            },
            Err(e) => RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(RpcError {
                    code: -32000,
                    message: format!("Failed to get block template: {}", e),
                }),
            },
        }
    }

    async fn submit_block(
        id: serde_json::Value,
        params: serde_json::Value,
        consensus: Arc<AsyncRwLock<Arc<ConsensusManager>>>,
    ) -> RpcResponse {
        let block_hex = params.as_str().unwrap_or("");
        let block_data = match hex::decode(block_hex) {
            Ok(data) => data,
            Err(_) => {
                return RpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(RpcError {
                        code: -32700,
                        message: "Invalid hex data".to_string(),
                    }),
                };
            }
        };

        let consensus = consensus.read().await;
        match consensus.submit_block(&block_data).await {
            Ok(_) => RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(serde_json::json!(null)),
                error: None,
            },
            Err(e) => RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(RpcError {
                    code: -32000,
                    message: format!("Failed to submit block: {}", e),
                }),
            },
        }
    }

    async fn get_mempool_info(id: serde_json::Value, consensus: Arc<AsyncRwLock<Arc<ConsensusManager>>>) -> RpcResponse {
        let consensus = consensus.read().await;
        let size = consensus.get_mempool_size().await;
        let mass = consensus.get_mempool_mass().await;
        RpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(serde_json::json!({
                "size": size,
                "bytes": mass, // Using mass as bytes approximation
                "mass": mass
            })),
            error: None,
        }
    }

    async fn get_raw_transaction(
        id: serde_json::Value,
        params: serde_json::Value,
        consensus: Arc<AsyncRwLock<Arc<ConsensusManager>>>,
    ) -> RpcResponse {
        let txid_hex = match params.as_str() {
            Some(s) => s,
            None => {
                return RpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(RpcError {
                        code: -32602,
                        message: "Expected hex transaction ID string".to_string(),
                    }),
                };
            }
        };
        let txid_bytes = match hex::decode(txid_hex) {
            Ok(b) => b,
            Err(_) => {
                return RpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(RpcError {
                        code: -32700,
                        message: "Invalid hex data".to_string(),
                    }),
                };
            }
        };
        let txid = jio_hashes::Hash::from_bytes(&txid_bytes);
        let consensus = consensus.read().await;
        match consensus.get_mempool_transaction(&txid).await {
            Some(tx_data) => RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(serde_json::json!(hex::encode(tx_data))),
                error: None,
            },
            None => RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(RpcError {
                    code: -32000,
                    message: "Transaction not found in mempool".to_string(),
                }),
            },
        }
    }

    async fn send_raw_transaction(
        id: serde_json::Value,
        params: serde_json::Value,
        consensus: Arc<AsyncRwLock<Arc<ConsensusManager>>>,
    ) -> RpcResponse {
        let tx_hex = params.as_str().unwrap_or("");
        let tx_data = match hex::decode(tx_hex) {
            Ok(data) => data,
            Err(_) => {
                return RpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(RpcError {
                        code: -32700,
                        message: "Invalid hex data".to_string(),
                    }),
                };
            }
        };

        let consensus = consensus.read().await;
        match consensus.submit_transaction(&tx_data).await {
            Ok(_) => RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(serde_json::json!(null)),
                error: None,
            },
            Err(e) => RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(RpcError { code: -32000, message: format!("Failed to submit transaction: {}", e) }),
            },
        }
    }

    async fn get_balance(id: serde_json::Value, wallet: Arc<RwLock<Wallet<Arc<ConsensusManager>>>>) -> RpcResponse {
        let wallet = wallet.read();
        let balance = wallet.total_balance();
        RpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(serde_json::json!(balance)),
            error: None,
        }
    }

    async fn get_new_address(id: serde_json::Value, wallet: Arc<RwLock<Wallet<Arc<ConsensusManager>>>>) -> RpcResponse {
        let mut wallet = wallet.write();
        // Create a new account with a generated name
        let account_name = format!("account_{}", std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs());
        
        match wallet.create_account(account_name.clone()) {
            Ok(_) => {
                if let Some(account) = wallet.get_account(&account_name) {
                    let address = account.address().to_string();
                    RpcResponse {
                        jsonrpc: "2.0".to_string(),
                        id,
                        result: Some(serde_json::json!(address)),
                        error: None,
                    }
                } else {
                    RpcResponse {
                        jsonrpc: "2.0".to_string(),
                        id,
                        result: None,
                        error: Some(RpcError {
                            code: -32000,
                            message: "Failed to retrieve account address".to_string(),
                        }),
                    }
                }
            }
            Err(e) => RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(RpcError {
                    code: -32000,
                    message: format!("Failed to create account: {}", e),
                }),
            },
        }
    }

    async fn start_mining(id: serde_json::Value, mining_manager: Arc<RwLock<Option<Arc<MiningManager>>>>) -> RpcResponse {
        let maybe_manager = {
            let guard = mining_manager.read();
            guard.as_ref().cloned()
        };
        if let Some(manager) = maybe_manager {
            match manager.start_mining().await {
                Ok(_) => RpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: Some(serde_json::json!(null)),
                    error: None,
                },
                Err(e) => RpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(RpcError {
                        code: -32000,
                        message: format!("Failed to start mining: {}", e),
                    }),
                },
            }
        } else {
            RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(RpcError {
                    code: -32000,
                    message: "Mining not enabled".to_string(),
                }),
            }
        }
    }

    async fn stop_mining(id: serde_json::Value, mining_manager: Arc<RwLock<Option<Arc<MiningManager>>>>) -> RpcResponse {
        let maybe_manager = {
            let guard = mining_manager.read();
            guard.as_ref().cloned()
        };
        if let Some(manager) = maybe_manager {
            match manager.stop_mining().await {
                Ok(_) => RpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: Some(serde_json::json!(null)),
                    error: None,
                },
                Err(e) => RpcResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(RpcError {
                        code: -32000,
                        message: format!("Failed to stop mining: {}", e),
                    }),
                },
            }
        } else {
            RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(RpcError {
                    code: -32000,
                    message: "Mining not enabled".to_string(),
                }),
            }
        }
    }

    async fn get_mining_stats(id: serde_json::Value, mining_manager: Arc<RwLock<Option<Arc<MiningManager>>>>) -> RpcResponse {
        let maybe_manager = {
            let guard = mining_manager.read();
            guard.as_ref().cloned()
        };
        if let Some(manager) = maybe_manager {
            let stats = manager.get_stats().await;
            RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(serde_json::json!({
                    "hash_rate": stats.hash_rate,
                    "blocks_found": stats.blocks_found,
                    "is_mining": stats.is_mining
                })),
                error: None,
            }
        } else {
            RpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(RpcError {
                    code: -32000,
                    message: "Mining not enabled".to_string(),
                }),
            }
        }
    }
}
