// Notification module for P2P events
use jio_hashes::Hash;
use tokio::sync::broadcast;

#[derive(Debug, Clone)]
pub enum P2PNotification {
    BlockReceived(Hash),
    PeerConnected(String),
    PeerDisconnected(String),
    TransactionReceived(Hash),
    BlockBroadcasted(Hash),
    TransactionBroadcasted(Hash),
}

pub struct NotificationManager {
    sender: broadcast::Sender<P2PNotification>,
}

impl NotificationManager {
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(1000); // Buffer size of 1000
        Self { sender }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<P2PNotification> {
        self.sender.subscribe()
    }

    pub fn notify_block_received(&self, block_hash: Hash) {
        let _ = self.sender.send(P2PNotification::BlockReceived(block_hash));
    }

    pub fn notify_peer_connected(&self, peer_id: String) {
        let _ = self.sender.send(P2PNotification::PeerConnected(peer_id));
    }

    pub fn notify_peer_disconnected(&self, peer_id: String) {
        let _ = self.sender.send(P2PNotification::PeerDisconnected(peer_id));
    }

    pub fn notify_transaction_received(&self, tx_hash: Hash) {
        let _ = self
            .sender
            .send(P2PNotification::TransactionReceived(tx_hash));
    }

    pub fn notify_block_broadcasted(&self, block_hash: Hash) {
        let _ = self
            .sender
            .send(P2PNotification::BlockBroadcasted(block_hash));
    }

    pub fn notify_transaction_broadcasted(&self, tx_hash: Hash) {
        let _ = self
            .sender
            .send(P2PNotification::TransactionBroadcasted(tx_hash));
    }
}
