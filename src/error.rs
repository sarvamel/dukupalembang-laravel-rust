use thiserror::Error;

/// Errors returned by the money primitives.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DukuError {
    /// The two operands use different currencies.
    #[error("currency mismatch: expected {expected}, found {found}")]
    CurrencyMismatch {
        /// Currency code of the left operand.
        expected: String,
        /// Currency code of the right operand.
        found: String,
    },
    /// A checked arithmetic operation overflowed `i64`.
    #[error("arithmetic overflow")]
    Overflow,
    /// An allocation was requested without any weight.
    #[error("allocation weights must not be empty")]
    EmptyWeights,
    /// An allocation weight was negative.
    #[error("allocation weight must be non-negative, found {weight}")]
    NegativeWeight {
        /// The rejected weight.
        weight: i64,
    },
    /// Every allocation weight was zero.
    #[error("allocation weights must not all be zero")]
    ZeroWeightSum,
    /// A currency code was not three ASCII uppercase letters.
    #[error("invalid currency code `{code}`: expected three ASCII uppercase letters")]
    InvalidCurrencyCode {
        /// The rejected code.
        code: String,
    },
    /// A currency exponent was outside the supported range.
    #[error("invalid currency exponent {exponent}: expected 0 to 3")]
    InvalidCurrencyExponent {
        /// The rejected exponent.
        exponent: u8,
    },
    /// A tax rate was outside the supported range.
    #[error("invalid tax rate {basis_points}: expected 0 to 10000 basis points")]
    InvalidTaxRate {
        /// The rejected rate in basis points.
        basis_points: i64,
    },
}
