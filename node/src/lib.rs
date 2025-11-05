//! Jio Full Node Library
//!
//! This crate provides the full node implementation for the Jio blockchain,
//! integrating consensus, mining, P2P networking, database, and wallet functionality.

pub mod config;
pub mod node;
pub mod rpc;

pub use config::NodeConfig;
pub use node::Node;
pub use rpc::RpcServer;
