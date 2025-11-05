use parking_lot::RwLock;
use std::net::SocketAddr;
// Arc not needed here
use tokio::net::TcpStream;
use tokio::sync::mpsc;

#[derive(Debug)]
pub struct Peer {
    pub id: String,
    pub address: SocketAddr,
    pub stream: RwLock<Option<TcpStream>>,
    pub connected: RwLock<bool>,
    message_sender: mpsc::UnboundedSender<Vec<u8>>,
}

impl Peer {
    pub fn new(id: String, address: SocketAddr) -> (Self, mpsc::UnboundedReceiver<Vec<u8>>) {
        let (tx, rx) = mpsc::unbounded_channel();

        (
            Self {
                id,
                address,
                stream: RwLock::new(None),
                connected: RwLock::new(false),
                message_sender: tx,
            },
            rx,
        )
    }

    pub fn set_connected(&self, stream: TcpStream) {
        *self.stream.write() = Some(stream);
        *self.connected.write() = true;
    }

    pub fn disconnect(&self) {
        *self.stream.write() = None;
        *self.connected.write() = false;
    }

    pub fn is_connected(&self) -> bool {
        *self.connected.read()
    }

    pub fn send_message(&self, message: Vec<u8>) -> Result<(), mpsc::error::SendError<Vec<u8>>> {
        self.message_sender.send(message)
    }
}

impl PartialEq for Peer {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Peer {}

impl std::hash::Hash for Peer {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}
