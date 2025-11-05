use num_bigint::BigUint;
use num_traits::identities::One;
use serde::{Deserialize, Serialize};
use std::ops::{Add, Sub, Mul, Div};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Serialize, Deserialize)]
pub struct Uint256(BigUint);

impl Uint256 {
    pub fn zero() -> Self {
        Self(BigUint::ZERO)
    }

    pub fn one() -> Self {
        Self(BigUint::one())
    }

    pub fn max_value() -> Self {
        Self(BigUint::from_bytes_be(&[0xFF; 32]))
    }

    pub fn from_u64(value: u64) -> Self {
        Self(BigUint::from(value))
    }

    pub fn from_bytes_be(bytes: &[u8]) -> Self {
        Self(BigUint::from_bytes_be(bytes))
    }

    pub fn to_bytes_be(&self) -> Vec<u8> {
        self.0.to_bytes_be()
    }

    pub fn is_zero(&self) -> bool {
        self.0 == BigUint::ZERO
    }

    pub fn to_f64(&self) -> f64 {
        // Simplified conversion - in practice, this might lose precision
        self.0.to_string().parse().unwrap_or(0.0)
    }

    pub fn from_f64(value: f64) -> Result<Self, &'static str> {
        if value < 0.0 {
            return Err("Cannot convert negative float to Uint256");
        }
        Ok(Self(BigUint::from(value as u64))) // Simplified
    }
}

impl Add for Uint256 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Uint256 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self(&self.0 - &other.0)
    }
}

impl Mul for Uint256 {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        Self(self.0 * other.0)
    }
}

impl Div for Uint256 {
    type Output = Self;

    fn div(self, other: Self) -> Self {
        if other.0 == BigUint::ZERO {
            Self(BigUint::ZERO)
        } else {
            Self(&self.0 / &other.0)
        }
    }
}
