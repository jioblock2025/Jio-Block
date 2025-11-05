use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::mpsc;

use super::peer::Peer;

#[derive(Debug)]
pub struct Hub {
    peers: RwLock<HashMap<String, Arc<Peer>>>,
    max_peers: usize,
    event_sender: mpsc::UnboundedSender<HubEvent>,
}

#[derive(Debug, Clone)]
pub enum HubEvent {
    PeerConnected(String),
    PeerDisconnected(String),
    MessageReceived(String, Vec<u8>),
}

impl Hub {
    pub fn new(max_peers: usize) -> (Self, mpsc::UnboundedReceiver<HubEvent>) {
        let (tx, rx) = mpsc::unbounded_channel();

        (
            Self {
                peers: RwLock::new(HashMap::new()),
                max_peers,
                event_sender: tx,
            },
            rx,
        )
    }

    pub fn add_peer(&self, peer_id: String, peer: Arc<Peer>) -> Result<(), String> {
        let mut peers = self.peers.write();

        if peers.len() >= self.max_peers {
            return Err("Maximum peers reached".to_string());
        }

        if peers.contains_key(&peer_id) {
            return Err("Peer already exists".to_string());
        }

        peers.insert(peer_id.clone(), peer);
        let _ = self.event_sender.send(HubEvent::PeerConnected(peer_id));

        Ok(())
    }

    pub fn remove_peer(&self, peer_id: &str) -> Option<Arc<Peer>> {
        let peer = self.peers.write().remove(peer_id);
        if peer.is_some() {
            let _ = self
                .event_sender
                .send(HubEvent::PeerDisconnected(peer_id.to_string()));
        }
        peer
    }

    pub fn get_peer(&self, peer_id: &str) -> Option<Arc<Peer>> {
        self.peers.read().get(peer_id).cloned()
    }

    pub fn get_all_peers(&self) -> Vec<Arc<Peer>> {
        self.peers.read().values().cloned().collect()
    }

    pub fn peer_count(&self) -> usize {
        self.peers.read().len()
    }

    pub fn broadcast(&self, _message: &[u8], exclude_peer: Option<&str>) {
        let peers = self.peers.read();
        for (peer_id, _peer) in peers.iter() {
            if Some(peer_id.as_str()) != exclude_peer {
                // Send message to peer (implementation depends on Peer struct)
                // _peer.send(_message);
            }
        }
    }

    pub async fn run(
        &self,
        listen_address: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Placeholder implementation for P2P hub run method
        // In a real implementation, this would start listening for connections,
        // handle incoming peers, manage the peer lifecycle, etc.
        println!("P2P Hub starting on {}", listen_address);

        // For now, just simulate running without actual networking
        // This prevents compilation errors while allowing the node to start
        tokio::signal::ctrl_c().await?;
        println!("P2P Hub shutting down");

        Ok(())
    }
}
