use secp256k1;
use secp256k1::Error as SecpError;

pub mod secp256k1_mod;
pub mod sign;
pub mod verify;

pub use secp256k1_mod::{PublicKey, PrivateKey, Signature};
pub use sign::sign;
pub use verify::verify_signature;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Signature verification failed")]
    SignatureVerificationFailed,
    #[error("Invalid signature format")]
    InvalidSignature,
    #[error("Secp256k1 error: {0}")]
    Secp256k1(#[from] SecpError),
}
