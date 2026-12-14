# Errors

Every fallible operation returns `Result<T, DukuError>`. `DukuError` implements
`std::error::Error` through `thiserror` and derives `Debug`, `PartialEq`, and `Eq`
(`src/error.rs:1-5`).

Package `dukupalembang-laravel` `0.1.1`, commit `1e81775`.

## Error shape

```rust
use dukupalembang_laravel::{Currency, DukuError, Money};

let error = Money::new(1_000, Currency::idr())
    .add(&Money::new(100, Currency::usd()))
    .unwrap_err();

assert!(matches!(error, DukuError::CurrencyMismatch { .. }));
```

`Display` produces the message declared on each variant. The variant, not the message text, is
the stable contract. The package does not carry an HTTP status or an error code.

## Errors

### `CurrencyMismatch`

| Item | Value |
| --- | --- |
| Cause | The two operands have different `Currency` values. |
| Retryable | No |
| Recovery | Convert both operands to one currency before the call. |
| Message | `currency mismatch: expected {expected}, found {found}` |
| Source | `src/error.rs:7-13` |

### `Overflow`

| Item | Value |
| --- | --- |
| Cause | A checked `i64` operation does not fit, including the final step of `mul_quantity`, `mul_bps`, `tax`, and `allocate`. |
| Retryable | No |
| Recovery | Use a smaller amount, or keep the wider value outside the package. |
| Message | `arithmetic overflow` |
| Source | `src/error.rs:15-16` |

### `EmptyWeights`

| Item | Value |
| --- | --- |
| Cause | `Money::allocate` receives an empty weight slice. |
| Retryable | No |
| Recovery | Pass at least one weight. |
| Message | `allocation weights must not be empty` |
| Source | `src/error.rs:18-19` |

### `NegativeWeight`

| Item | Value |
| --- | --- |
| Cause | A weight in `Money::allocate` is below zero. |
| Retryable | No |
| Recovery | Pass non-negative weights. |
| Message | `allocation weight must be non-negative, found {weight}` |
| Source | `src/error.rs:21-25` |

### `ZeroWeightSum`

| Item | Value |
| --- | --- |
| Cause | Every allocation weight is zero. |
| Retryable | No |
| Recovery | Pass at least one positive weight. |
| Message | `allocation weights must not all be zero` |
| Source | `src/error.rs:27-28` |

### `InvalidCurrencyCode`

| Item | Value |
| --- | --- |
| Cause | `Currency::new` receives a code that is not exactly three ASCII uppercase letters. |
| Retryable | No |
| Recovery | Pass a code such as `IDR`, `USD`, or `SGD`. |
| Message | `invalid currency code \`{code}\`: expected three ASCII uppercase letters` |
| Source | `src/error.rs:30-34` |

### `InvalidCurrencyExponent`

| Item | Value |
| --- | --- |
| Cause | `Currency::new` receives an exponent above 3. |
| Retryable | No |
| Recovery | Pass 0, 1, 2, or 3. |
| Message | `invalid currency exponent {exponent}: expected 0 to 3` |
| Source | `src/error.rs:36-40` |

### `InvalidTaxRate`

| Item | Value |
| --- | --- |
| Cause | `TaxRate::new` receives basis points outside `0..=10_000`. |
| Retryable | No |
| Recovery | Pass a rate from 0 to 100 percent. |
| Message | `invalid tax rate {basis_points}: expected 0 to 10000 basis points` |
| Source | `src/error.rs:42-46` |

## Retry summary

| Error | Retryable after a fix |
| --- | --- |
| `CurrencyMismatch` | Yes, after converting the operand. |
| `Overflow` | Yes, after reducing the value. |
| `EmptyWeights` | Yes, after passing a weight. |
| `NegativeWeight` | Yes, after correcting the weight. |
| `ZeroWeightSum` | Yes, after adding a positive weight. |
| `InvalidCurrencyCode` | Yes, after correcting the code. |
| `InvalidCurrencyExponent` | Yes, after correcting the exponent. |
| `InvalidTaxRate` | Yes, after correcting the rate. |

No variant represents a transient condition. The package performs no I/O, so a plain retry
without a change repeats the same error.

## Sources

- `src/error.rs:5` — the enum and every variant.
- `src/currency.rs:19` — code and exponent validation.
- `src/rate.rs:14` — tax-rate validation.
- `src/money.rs:52-125` — arithmetic, tax, and allocation failure sites.
