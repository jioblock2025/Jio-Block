use jio_crypto::{sign, verify_signature, Error, PrivateKey, PublicKey};
use jio_hashes::Hash;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Represents a cryptographic keypair for the wallet
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyPair {
    pub private_key: PrivateKey,
    pub public_key: PublicKey,
}

impl KeyPair {
    /// Generate a new random keypair
    pub fn generate() -> Self {
        let private_key = PrivateKey::generate();
        let public_key = private_key.to_public_key();

        Self {
            private_key,
            public_key,
        }
    }

    /// Create a keypair from an existing private key
    pub fn from_private_key(private_key: PrivateKey) -> Self {
        let public_key = private_key.to_public_key();

        Self {
            private_key,
            public_key,
        }
    }

    /// Sign a message hash with the private key
    pub fn sign(&self, message_hash: &Hash) -> Result<jio_crypto::Signature, Error> {
        sign(&self.private_key, &message_hash.to_bytes())
    }

    /// Verify a signature against a message hash
    pub fn verify(
        &self,
        message_hash: &Hash,
        signature: &jio_crypto::Signature,
    ) -> Result<bool, Error> {
        verify_signature(&self.public_key, &message_hash.to_bytes(), signature)
    }

    /// Get the address derived from the public key
    pub fn address(&self) -> Address {
        Address::from_public_key(&self.public_key)
    }
}

/// Wallet address derived from a public key
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Address(pub Hash);

impl Address {
    /// Create an address from a public key
    pub fn from_public_key(public_key: &PublicKey) -> Self {
        let pubkey_bytes = public_key.to_bytes();
        let hash = Hash::new(&pubkey_bytes);
        Self(hash)
    }

    /// Get the underlying hash
    pub fn as_hash(&self) -> &Hash {
        &self.0
    }

    /// Convert to a string representation
    pub fn to_string(&self) -> String {
        hex::encode(self.0.to_bytes())
    }

    /// Create from a string representation
    pub fn from_string(s: &str) -> Result<Self, hex::FromHexError> {
        let bytes = hex::decode(s)?;
        let bytes: [u8; 32] = bytes
            .try_into()
            .map_err(|_| hex::FromHexError::InvalidStringLength)?;
        let hash = Hash::from_bytes(&bytes);
        Ok(Self(hash))
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}
