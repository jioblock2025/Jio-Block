use crate::Uint256;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Difficulty {
    pub target: Uint256,
}

impl Difficulty {
    pub fn from_compact(compact: u32) -> Self {
        // Decode compact representation to target
        let target;
        let exponent = ((compact >> 24) & 0xFF) as usize;
        let mantissa = compact & 0x00FFFFFF;

        if exponent <= 3 {
            target = Uint256::from_u64((mantissa >> (8 * (3 - exponent))) as u64);
        } else {
            let mut bytes = [0u8; 32];
            let start = 32 - exponent + 3;
            if start < 32 {
                let mantissa_bytes = mantissa.to_be_bytes();
                bytes[start..start + 3].copy_from_slice(&mantissa_bytes[1..]);
                bytes[start - 1] = mantissa_bytes[0];
            }
            target = Uint256::from_bytes_be(&bytes);
        }

        Self { target }
    }

    pub fn from_target_u64(target: u64) -> Self {
        Self {
            target: Uint256::from_u64(target),
        }
    }

    pub fn to_compact(&self) -> u32 {
        // Encode target to compact representation
        let bytes = self.target.to_bytes_be();

        // Find first non-zero byte
        let mut first_non_zero = 0;
        for (i, &byte) in bytes.iter().enumerate() {
            if byte != 0 {
                first_non_zero = i;
                break;
            }
        }

        let exponent = (32 - first_non_zero) as u32;
        let mantissa = if first_non_zero < 32 {
            ((bytes[first_non_zero] as u32) << 16) |
            ((*bytes.get(first_non_zero + 1).unwrap_or(&0) as u32) << 8) |
            (*bytes.get(first_non_zero + 2).unwrap_or(&0) as u32)
        } else {
            0
        };

        let compact = (exponent << 24) | (mantissa & 0x00FFFFFF);
        compact
    }

    pub fn check_pow(&self, hash: &Uint256) -> bool {
        hash <= &self.target
    }

    pub fn max_target() -> Uint256 {
        Uint256::from_bytes_be(&[0xFF; 32])
    }

    pub fn min_target() -> Uint256 {
        Uint256::one()
    }
}
