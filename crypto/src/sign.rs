use secp256k1::{Secp256k1};
use crate::{Signature, PrivateKey, Error};

pub fn sign(private_key: &PrivateKey, message: &[u8]) -> Result<Signature, Error> {
    let secp = Secp256k1::new();
    let message = secp256k1::Message::from_digest_slice(message)?;
    let signature = secp.sign_ecdsa(&message, &private_key.0);
    Ok(Signature(signature))
}
