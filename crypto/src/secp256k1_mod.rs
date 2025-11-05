use secp256k1::{ecdsa::Signature as SecpSignature, PublicKey as SecpPublicKey, SecretKey, Secp256k1};
use serde::{Serialize, Deserialize};

pub mod public_key_serde {
    use super::*;
    use serde::{Deserializer, Serializer};

    pub fn serialize<S>(key: &SecpPublicKey, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_bytes(&key.serialize())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<SecpPublicKey, D::Error>
    where
        D: Deserializer<'de>,
    {
        let bytes: Vec<u8> = serde::Deserialize::deserialize(deserializer)?;
        SecpPublicKey::from_slice(&bytes).map_err(serde::de::Error::custom)
    }
}

pub mod private_key_serde {
    use super::*;
    use serde::{Deserializer, Serializer};

    pub fn serialize<S>(key: &SecretKey, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_bytes(&key.secret_bytes())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<SecretKey, D::Error>
    where
        D: Deserializer<'de>,
    {
        let bytes: Vec<u8> = serde::Deserialize::deserialize(deserializer)?;
        SecretKey::from_slice(&bytes).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicKey(#[serde(with = "public_key_serde")] pub SecpPublicKey);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivateKey(#[serde(with = "private_key_serde")] pub SecretKey);

#[derive(Debug, Clone)]
pub struct Signature(pub SecpSignature);

impl PublicKey {
    pub fn from_slice(data: &[u8]) -> Result<Self, secp256k1::Error> {
        Ok(Self(SecpPublicKey::from_slice(data)?))
    }

    pub fn to_bytes(&self) -> [u8; 33] {
        self.0.serialize()
    }
}

impl PrivateKey {
    pub fn from_slice(data: &[u8]) -> Result<Self, secp256k1::Error> {
        Ok(Self(SecretKey::from_slice(data)?))
    }

    pub fn generate() -> Self {
        let secp = Secp256k1::new();
        let (secret_key, _) = secp.generate_keypair(&mut secp256k1::rand::thread_rng());
        Self(secret_key)
    }

    pub fn to_public_key(&self) -> PublicKey {
        let secp = Secp256k1::new();
        let public_key = secp256k1::PublicKey::from_secret_key(&secp, &self.0);
        PublicKey(public_key)
    }
}

impl Signature {
    pub fn from_compact(data: &[u8]) -> Result<Self, secp256k1::Error> {
        Ok(Self(SecpSignature::from_compact(data)?))
    }

    pub fn to_bytes(&self) -> [u8; 64] {
        self.0.serialize_compact()
    }
}
