use serde::{Deserialize, Serialize};

use crate::DukuError;

/// A currency and the number of decimal digits in its minor unit.
///
/// The code is three ASCII uppercase letters, and the exponent is between 0 and 3.
/// Construct values with [`Currency::new`]; the struct fields stay private so an
/// invalid currency cannot be created by hand.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "CurrencyParts", into = "CurrencyParts")]
pub struct Currency {
    code: String,
    exponent: u8,
}

impl Currency {
    /// Creates a currency from a three-letter code and an exponent between 0 and 3.
    pub fn new(code: impl Into<String>, exponent: u8) -> Result<Self, DukuError> {
        let code = code.into();
        if code.len() != 3 || !code.bytes().all(|byte| byte.is_ascii_uppercase()) {
            return Err(DukuError::InvalidCurrencyCode { code });
        }
        if exponent > 3 {
            return Err(DukuError::InvalidCurrencyExponent { exponent });
        }
        Ok(Self { code, exponent })
    }

    /// The Indonesian rupiah, whose minor unit has no decimal digits.
    pub fn idr() -> Self {
        Self::new("IDR", 0).expect("IDR is a valid currency")
    }

    /// The United States dollar, whose minor unit has two decimal digits.
    pub fn usd() -> Self {
        Self::new("USD", 2).expect("USD is a valid currency")
    }

    /// The Kuwaiti dinar, whose minor unit has three decimal digits.
    pub fn kwd() -> Self {
        Self::new("KWD", 3).expect("KWD is a valid currency")
    }

    /// The three-letter currency code.
    pub fn code(&self) -> &str {
        &self.code
    }

    /// The number of decimal digits in the minor unit.
    pub fn exponent(&self) -> u8 {
        self.exponent
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct CurrencyParts {
    code: String,
    exponent: u8,
}

impl TryFrom<CurrencyParts> for Currency {
    type Error = DukuError;

    fn try_from(parts: CurrencyParts) -> Result<Self, Self::Error> {
        Self::new(parts.code, parts.exponent)
    }
}

impl From<Currency> for CurrencyParts {
    fn from(currency: Currency) -> Self {
        Self {
            code: currency.code,
            exponent: currency.exponent,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_malformed_codes() {
        assert!(matches!(
            Currency::new("idr", 0),
            Err(DukuError::InvalidCurrencyCode { .. })
        ));
        assert!(Currency::new("IDRR", 0).is_err());
        assert!(Currency::new("ID1", 0).is_err());
    }

    #[test]
    fn rejects_unsupported_exponents() {
        assert!(matches!(
            Currency::new("IDR", 4),
            Err(DukuError::InvalidCurrencyExponent { exponent: 4 })
        ));
        assert!(Currency::new("KWD", 3).is_ok());
    }

    #[test]
    fn serialization_round_trips_and_validates() {
        let currency = Currency::usd();
        let json = serde_json::to_string(&currency).unwrap();
        assert_eq!(json, r#"{"code":"USD","exponent":2}"#);
        assert_eq!(serde_json::from_str::<Currency>(&json).unwrap(), currency);
        assert!(serde_json::from_str::<Currency>(r#"{"code":"usd","exponent":2}"#).is_err());
    }
}
