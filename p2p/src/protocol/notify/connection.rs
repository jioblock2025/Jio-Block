use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub enum ConnectionEvent {
    Connected { peer_id: String },
    Disconnected { peer_id: String },
    MessageReceived { peer_id: String, message: Vec<u8> },
    Error { peer_id: String, error: String },
}

pub struct ConnectionNotifier {
    sender: mpsc::UnboundedSender<ConnectionEvent>,
}

impl ConnectionNotifier {
    pub fn new() -> (Self, mpsc::UnboundedReceiver<ConnectionEvent>) {
        let (tx, rx) = mpsc::unbounded_channel();
        (Self { sender: tx }, rx)
    }

    pub fn notify_connected(&self, peer_id: String) {
        let _ = self.sender.send(ConnectionEvent::Connected { peer_id });
    }

    pub fn notify_disconnected(&self, peer_id: String) {
        let _ = self.sender.send(ConnectionEvent::Disconnected { peer_id });
    }

    pub fn notify_message(&self, peer_id: String, message: Vec<u8>) {
        let _ = self.sender.send(ConnectionEvent::MessageReceived { peer_id, message });
    }

    pub fn notify_error(&self, peer_id: String, error: String) {
        let _ = self.sender.send(ConnectionEvent::Error { peer_id, error });
    }
}
