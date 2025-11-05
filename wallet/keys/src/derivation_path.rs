use serde::{Deserialize, Serialize};
use std::fmt;

/// Derivation path for HD wallet key derivation
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivationPath {
    purpose: u32,
    coin_type: u32,
    account: u32,
    change: u32,
    address_index: u32,
}

impl DerivationPath {
    /// Create a new derivation path
    pub fn new(purpose: u32, coin_type: u32, account: u32, change: u32, address_index: u32) -> Self {
        Self {
            purpose,
            coin_type,
            account,
            change,
            address_index,
        }
    }

    /// Standard BIP44 derivation path for Jio (m/44'/0'/0'/0/0)
    pub fn bip44(account: u32, change: u32, address_index: u32) -> Self {
        Self::new(44, 0, account, change, address_index)
    }

    /// Get the path components
    pub fn components(&self) -> (u32, u32, u32, u32, u32) {
        (self.purpose, self.coin_type, self.account, self.change, self.address_index)
    }

    /// Convert to string representation
    pub fn to_string(&self) -> String {
        format!("m/{}/{}/{}/{}/{}", self.purpose, self.coin_type, self.account, self.change, self.address_index)
    }
}

impl Default for DerivationPath {
    fn default() -> Self {
        Self::bip44(0, 0, 0)
    }
}

impl fmt::Display for DerivationPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}
