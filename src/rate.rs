use serde::{Deserialize, Serialize};

use crate::DukuError;

/// A tax rate stored in basis points, where 1100 is 11 percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "i64", into = "i64")]
pub struct TaxRate {
    basis_points: i64,
}

impl TaxRate {
    /// Creates a tax rate between 0 and 10000 basis points.
    pub fn new(basis_points: i64) -> Result<Self, DukuError> {
        if !(0..=10_000).contains(&basis_points) {
            return Err(DukuError::InvalidTaxRate { basis_points });
        }
        Ok(Self { basis_points })
    }

    /// The rate in basis points.
    pub fn basis_points(self) -> i64 {
        self.basis_points
    }
}

impl TryFrom<i64> for TaxRate {
    type Error = DukuError;

    fn try_from(basis_points: i64) -> Result<Self, Self::Error> {
        Self::new(basis_points)
    }
}

impl From<TaxRate> for i64 {
    fn from(rate: TaxRate) -> Self {
        rate.basis_points
    }
}

/// How a fractional minor unit is rounded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rounding {
    /// Round half away from zero.
    #[default]
    HalfUp,
    /// Round half to the nearest even minor unit.
    HalfEven,
    /// Truncate toward zero.
    Down,
    /// Round away from zero whenever there is a remainder.
    Up,
}

/// Whether a tax amount is already contained in a total.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaxMode {
    /// The total already contains the tax, so net is the total minus the tax.
    Inclusive,
    /// The tax is added on top of the net amount.
    Exclusive,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_basis_points() {
        assert_eq!(TaxRate::new(1100).unwrap().basis_points(), 1100);
        assert_eq!(TaxRate::new(0).unwrap().basis_points(), 0);
        assert_eq!(TaxRate::new(10_000).unwrap().basis_points(), 10_000);
        assert!(TaxRate::new(-1).is_err());
        assert!(TaxRate::new(10_001).is_err());
    }

    #[test]
    fn tax_rate_serialization_validates() {
        assert_eq!(serde_json::to_string(&TaxRate::new(1100).unwrap()).unwrap(), "1100");
        assert!(serde_json::from_str::<TaxRate>("-5").is_err());
    }
}
