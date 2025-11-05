use secp256k1::{Secp256k1};
use crate::{Signature, PublicKey, Error};

pub fn verify_signature(public_key: &PublicKey, message: &[u8], signature: &Signature) -> Result<bool, Error> {
    let secp = Secp256k1::new();
    let message = secp256k1::Message::from_digest_slice(message)?;
    Ok(secp.verify_ecdsa(&message, &signature.0, &public_key.0).is_ok())
}
