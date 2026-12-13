use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Currency, DukuError, Rounding, TaxMode, TaxRate};

/// An amount in a currency's minor unit.
///
/// `amount` counts minor units and is never a floating-point number. For example,
/// `Money::new(1250, Currency::usd())` is 12.50 USD.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    amount: i64,
    currency: Currency,
}

/// The per-row amounts produced by [`Money::allocate`].
pub type Allocation = Vec<Money>;

impl Money {
    /// Creates an amount in the given currency.
    pub fn new(amount: i64, currency: Currency) -> Self {
        Self { amount, currency }
    }

    /// Creates a zero amount in the given currency.
    pub fn zero(currency: Currency) -> Self {
        Self::new(0, currency)
    }

    /// The amount in minor units.
    pub fn amount(&self) -> i64 {
        self.amount
    }

    /// The amount's currency.
    pub fn currency(&self) -> &Currency {
        &self.currency
    }

    /// Returns `true` when the amount is zero.
    pub fn is_zero(&self) -> bool {
        self.amount == 0
    }

    /// Returns `true` when the amount is below zero.
    pub fn is_negative(&self) -> bool {
        self.amount < 0
    }

    /// Adds two amounts in the same currency.
    pub fn add(&self, other: &Money) -> Result<Money, DukuError> {
        self.ensure_same_currency(other)?;
        let amount = self.amount.checked_add(other.amount).ok_or(DukuError::Overflow)?;
        Ok(Money::new(amount, self.currency.clone()))
    }

    /// Subtracts `other` from `self`, requiring the same currency.
    pub fn sub(&self, other: &Money) -> Result<Money, DukuError> {
        self.ensure_same_currency(other)?;
        let amount = self.amount.checked_sub(other.amount).ok_or(DukuError::Overflow)?;
        Ok(Money::new(amount, self.currency.clone()))
    }

    /// Multiplies the amount by an integer quantity, rejecting overflow.
    pub fn mul_quantity(&self, quantity: i64) -> Result<Money, DukuError> {
        let product = i128::from(self.amount) * i128::from(quantity);
        let amount = i64::try_from(product).map_err(|_| DukuError::Overflow)?;
        Ok(Money::new(amount, self.currency.clone()))
    }

    /// Multiplies the amount by a rate in basis points, then rounds.
    pub fn mul_bps(&self, basis_points: i64, rounding: Rounding) -> Result<Money, DukuError> {
        let scaled = i128::from(self.amount) * i128::from(basis_points);
        let amount = divide_rounded(scaled, 10_000, rounding)?;
        Ok(Money::new(amount, self.currency.clone()))
    }

    /// Returns the tax contained in or added to the amount.
    ///
    /// With [`TaxMode::Exclusive`] the result is added to the amount. With
    /// [`TaxMode::Inclusive`] the amount already contains the tax, so the net amount is
    /// `amount - tax` and the result is exact: `net + tax == amount`.
    pub fn tax(&self, rate: TaxRate, mode: TaxMode, rounding: Rounding) -> Result<Money, DukuError> {
        let amount = match mode {
            TaxMode::Exclusive => {
                let scaled = i128::from(self.amount) * i128::from(rate.basis_points());
                divide_rounded(scaled, 10_000, rounding)?
            }
            TaxMode::Inclusive => {
                let denominator = 10_000 + i128::from(rate.basis_points());
                let net = divide_rounded(i128::from(self.amount) * 10_000, denominator, rounding)?;
                self.amount.checked_sub(net).ok_or(DukuError::Overflow)?
            }
        };
        Ok(Money::new(amount, self.currency.clone()))
    }

    /// Splits the amount across weighted rows with the largest-remainder method.
    ///
    /// The parts always sum to `self.amount`. Weights must be non-negative, not empty,
    /// and not all zero. Ties go to the lowest index.
    pub fn allocate(&self, weights: &[i64]) -> Result<Allocation, DukuError> {
        if weights.is_empty() {
            return Err(DukuError::EmptyWeights);
        }

        let mut total_weight: i128 = 0;
        for &weight in weights {
            if weight < 0 {
                return Err(DukuError::NegativeWeight { weight });
            }
            total_weight += i128::from(weight);
        }
        if total_weight == 0 {
            return Err(DukuError::ZeroWeightSum);
        }
        let total_weight = u128::try_from(total_weight).expect("total weight is positive");

        let negative = self.amount.is_negative();
        let total = i128::from(self.amount).unsigned_abs();
        let mut amounts = Vec::with_capacity(weights.len());
        let mut remainders = Vec::with_capacity(weights.len());
        let mut allocated: u128 = 0;

        for &weight in weights {
            let product = total * u128::from(weight.unsigned_abs());
            let base = product / total_weight;
            allocated += base;
            amounts.push(base);
            remainders.push(product % total_weight);
        }

        let leftover = usize::try_from(total - allocated).map_err(|_| DukuError::Overflow)?;
        let mut order: Vec<usize> = (0..weights.len()).collect();
        order.sort_by(|&left, &right| remainders[right].cmp(&remainders[left]).then(left.cmp(&right)));
        for &index in order.iter().take(leftover) {
            amounts[index] += 1;
        }

        let currency = self.currency.clone();
        amounts
            .into_iter()
            .map(|amount| {
                let magnitude = i128::try_from(amount).map_err(|_| DukuError::Overflow)?;
                let signed = if negative {
                    magnitude.checked_neg().ok_or(DukuError::Overflow)?
                } else {
                    magnitude
                };
                let amount = i64::try_from(signed).map_err(|_| DukuError::Overflow)?;
                Ok(Money::new(amount, currency.clone()))
            })
            .collect()
    }

    /// Formats the amount using the currency code and exponent.
    ///
    /// Thousands are separated with `,` and the minor unit with `.`. For example,
    /// `IDR 1,234,567`, `USD 1,234.56`, or `-KWD 1.234`.
    pub fn format(&self) -> String {
        let negative = self.amount.is_negative();
        let magnitude = i128::from(self.amount).unsigned_abs();
        let exponent = u32::from(self.currency.exponent());
        let divisor = 10u128.pow(exponent);
        let mut body = group_thousands(magnitude / divisor);
        if exponent > 0 {
            body.push('.');
            body.push_str(&format!("{:0width$}", magnitude % divisor, width = exponent as usize));
        }
        let sign = if negative { "-" } else { "" };
        format!("{sign}{} {body}", self.currency.code())
    }

    fn ensure_same_currency(&self, other: &Money) -> Result<(), DukuError> {
        if self.currency != other.currency {
            return Err(DukuError::CurrencyMismatch {
                expected: self.currency.code().to_owned(),
                found: other.currency.code().to_owned(),
            });
        }
        Ok(())
    }
}

impl fmt::Display for Money {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.format())
    }
}

fn divide_rounded(numerator: i128, denominator: i128, rounding: Rounding) -> Result<i64, DukuError> {
    debug_assert!(denominator > 0, "denominator must be positive");
    let negative = numerator.is_negative();
    let magnitude = numerator.unsigned_abs();
    let denominator = u128::try_from(denominator).map_err(|_| DukuError::Overflow)?;
    let quotient = magnitude / denominator;
    let remainder = magnitude % denominator;
    let mut rounded = quotient;

    if remainder != 0 {
        let bump = match rounding {
            Rounding::Down => false,
            Rounding::Up => true,
            Rounding::HalfUp => remainder * 2 >= denominator,
            Rounding::HalfEven => {
                let doubled = remainder * 2;
                doubled > denominator || (doubled == denominator && quotient % 2 == 1)
            }
        };
        if bump {
            rounded += 1;
        }
    }

    let magnitude = i128::try_from(rounded).map_err(|_| DukuError::Overflow)?;
    let signed = if negative {
        magnitude.checked_neg().ok_or(DukuError::Overflow)?
    } else {
        magnitude
    };
    i64::try_from(signed).map_err(|_| DukuError::Overflow)
}

fn group_thousands(value: u128) -> String {
    let digits = value.to_string();
    let mut output = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            output.push(',');
        }
        output.push(digit);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idr(amount: i64) -> Money {
        Money::new(amount, Currency::idr())
    }

    #[test]
    fn adds_and_subtracts_same_currency() {
        assert_eq!(idr(1_000).add(&idr(250)).unwrap(), idr(1_250));
        assert_eq!(idr(1_000).sub(&idr(250)).unwrap(), idr(750));
        assert_eq!(idr(-500).sub(&idr(250)).unwrap(), idr(-750));
    }

    #[test]
    fn rejects_currency_mismatch() {
        let error = idr(1_000).add(&Money::new(100, Currency::usd())).unwrap_err();
        assert_eq!(
            error,
            DukuError::CurrencyMismatch {
                expected: "IDR".to_owned(),
                found: "USD".to_owned(),
            }
        );
    }

    #[test]
    fn add_rejects_overflow() {
        let money = Money::new(i64::MAX, Currency::idr());
        assert_eq!(money.add(&idr(1)).unwrap_err(), DukuError::Overflow);
    }

    #[test]
    fn sub_rejects_overflow() {
        assert_eq!(
            Money::new(i64::MIN, Currency::idr()).sub(&idr(1)).unwrap_err(),
            DukuError::Overflow
        );
        assert_eq!(
            Money::new(i64::MAX, Currency::idr()).sub(&idr(-1)).unwrap_err(),
            DukuError::Overflow
        );
    }

    #[test]
    fn full_rate_exclusive_tax_equals_the_amount() {
        let rate = TaxRate::new(10_000).unwrap();

        assert_eq!(
            idr(1_234).tax(rate, TaxMode::Exclusive, Rounding::HalfUp).unwrap(),
            idr(1_234)
        );
    }

    #[test]
    fn inclusive_tax_keeps_net_and_tax_exact() {
        let roundings = [Rounding::HalfUp, Rounding::HalfEven, Rounding::Down, Rounding::Up];

        for basis_points in [0, 1, 1_100, 9_999, 10_000] {
            let rate = TaxRate::new(basis_points).unwrap();

            for amount in [-1_001i64, -7, -1, 0, 1, 7, 999, 1_001, i64::MIN, i64::MAX] {
                let total = Money::new(amount, Currency::idr());

                for rounding in roundings {
                    let tax = total.tax(rate, TaxMode::Inclusive, rounding).unwrap();
                    let net = total.sub(&tax).unwrap();

                    assert_eq!(
                        net.add(&tax).unwrap(),
                        total,
                        "amount {amount} at {basis_points} bps with {rounding:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn multiplies_by_integer_quantity() {
        assert_eq!(idr(1_250).mul_quantity(4).unwrap(), idr(5_000));
        assert_eq!(idr(-1_250).mul_quantity(4).unwrap(), idr(-5_000));
        assert_eq!(
            Money::new(i64::MAX, Currency::idr()).mul_quantity(2).unwrap_err(),
            DukuError::Overflow
        );
    }

    #[test]
    fn rounds_basis_points_at_the_half() {
        assert_eq!(idr(100).mul_bps(50, Rounding::HalfUp).unwrap(), idr(1));
        assert_eq!(idr(100).mul_bps(50, Rounding::HalfEven).unwrap(), idr(0));
        assert_eq!(idr(100).mul_bps(50, Rounding::Down).unwrap(), idr(0));
        assert_eq!(idr(100).mul_bps(50, Rounding::Up).unwrap(), idr(1));

        assert_eq!(idr(300).mul_bps(50, Rounding::HalfEven).unwrap(), idr(2));
        assert_eq!(idr(-100).mul_bps(50, Rounding::HalfUp).unwrap(), idr(-1));
        assert_eq!(idr(-100).mul_bps(50, Rounding::HalfEven).unwrap(), idr(0));
        assert_eq!(idr(-100).mul_bps(50, Rounding::Down).unwrap(), idr(0));
        assert_eq!(idr(-100).mul_bps(50, Rounding::Up).unwrap(), idr(-1));
    }

    #[test]
    fn exclusive_tax_is_added_to_the_net() {
        let rate = TaxRate::new(1100).unwrap();
        let tax = idr(1100).tax(rate, TaxMode::Exclusive, Rounding::HalfUp).unwrap();
        assert_eq!(tax, idr(121));
    }

    #[test]
    fn inclusive_tax_and_net_sum_to_the_total() {
        let rate = TaxRate::new(1100).unwrap();
        let total = idr(1100);
        let tax = total.tax(rate, TaxMode::Inclusive, Rounding::HalfUp).unwrap();
        let net = total.sub(&tax).unwrap();
        assert_eq!(net, idr(991));
        assert_eq!(net.add(&tax).unwrap(), total);
    }

    #[test]
    fn allocation_always_sums_to_the_total() {
        let weight_cases: [&[i64]; 6] = [&[1], &[1, 1], &[1, 2, 3], &[0, 5, 0], &[7, 11, 13, 17], &[1, 0]];
        for amount in [-1_000i64, -7, -1, 0, 1, 7, 999, 1_000, 123_456, i64::MIN, i64::MAX] {
            for weights in weight_cases {
                let parts = Money::new(amount, Currency::idr()).allocate(weights).unwrap();
                let sum: i128 = parts.iter().map(|part| i128::from(part.amount())).sum();
                assert_eq!(sum, i128::from(amount), "amount {amount} with weights {weights:?}");
                assert_eq!(parts.len(), weights.len());
            }
        }
    }

    #[test]
    fn allocation_uses_largest_remainders() {
        assert_eq!(idr(10).allocate(&[1, 1, 1]).unwrap(), vec![idr(4), idr(3), idr(3)]);
        assert_eq!(idr(5).allocate(&[1, 1, 1]).unwrap(), vec![idr(2), idr(2), idr(1)]);
    }

    #[test]
    fn allocation_rejects_bad_weights() {
        assert_eq!(idr(10).allocate(&[]).unwrap_err(), DukuError::EmptyWeights);
        assert_eq!(
            idr(10).allocate(&[1, -1]).unwrap_err(),
            DukuError::NegativeWeight { weight: -1 }
        );
        assert_eq!(idr(10).allocate(&[0, 0]).unwrap_err(), DukuError::ZeroWeightSum);
    }

    #[test]
    fn formats_each_exponent() {
        assert_eq!(idr(1_234_567).format(), "IDR 1,234,567");
        assert_eq!(idr(0).format(), "IDR 0");
        assert_eq!(Money::new(123_456, Currency::usd()).format(), "USD 1,234.56");
        assert_eq!(Money::new(-123_456, Currency::usd()).format(), "-USD 1,234.56");
        assert_eq!(Money::new(1_234_567, Currency::kwd()).format(), "KWD 1,234.567");
        assert_eq!(idr(5).to_string(), "IDR 5");
        assert_eq!(
            Money::new(i64::MIN, Currency::idr()).format(),
            "-IDR 9,223,372,036,854,775,808"
        );
    }

    #[test]
    fn serialization_round_trips() {
        let money = Money::new(1234, Currency::usd());
        let json = serde_json::to_string(&money).unwrap();
        assert_eq!(json, r#"{"amount":1234,"currency":{"code":"USD","exponent":2}}"#);
        assert_eq!(serde_json::from_str::<Money>(&json).unwrap(), money);
    }
}
