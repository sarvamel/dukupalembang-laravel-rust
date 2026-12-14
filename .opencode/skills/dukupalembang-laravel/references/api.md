# API

Scope: the public surface of `dukupalembang-laravel`. Version: `0.1.1` (`1e81775`).
Mirrors: `docs/api` has no page; this file mirrors `README.md#api` and `docs/usage.md`.

## Types

### `Currency`

| Item | Value |
| --- | --- |
| Shape | `struct Currency { code: String, exponent: u8 }` with private fields |
| Constructor | `Currency::new(code: impl Into<String>, exponent: u8) -> Result<Currency, DukuError>` |
| Ready-made | `Currency::idr() -> Currency`, `Currency::usd() -> Currency`, `Currency::kwd() -> Currency` |
| Accessors | `code(&self) -> &str`, `exponent(&self) -> u8` |
| Traits | `Clone`, `Debug`, `PartialEq`, `Eq`, `Hash`, `Serialize`, `Deserialize` |
| Source | `src/currency.rs:12-53` |

### `Money`

| Item | Value |
| --- | --- |
| Shape | `struct Money { amount: i64, currency: Currency }` with private fields |
| Constructors | `Money::new(amount: i64, currency: Currency) -> Money`, `Money::zero(currency: Currency) -> Money` |
| Accessors | `amount(&self) -> i64`, `currency(&self) -> &Currency` |
| Predicates | `is_zero(&self) -> bool`, `is_negative(&self) -> bool` |
| Traits | `Clone`, `Debug`, `PartialEq`, `Eq`, `Serialize`, `Deserialize`, `Display` |
| Source | `src/money.rs:12-186` |

### `TaxRate`

| Item | Value |
| --- | --- |
| Shape | `struct TaxRate { basis_points: i64 }` with private fields |
| Constructor | `TaxRate::new(basis_points: i64) -> Result<TaxRate, DukuError>`; accepts `0..=10_000` |
| Accessor | `basis_points(self) -> i64` |
| Serde | Serializes as an integer and validates on deserialize |
| Source | `src/rate.rs:8-39` |

### `Rounding`

| Item | Value |
| --- | --- |
| Shape | `enum Rounding { HalfUp, HalfEven, Down, Up }` |
| Default | `HalfUp` |
| Traits | `Clone`, `Copy`, `Debug`, `Default`, `PartialEq`, `Eq`, `Serialize`, `Deserialize` |
| Source | `src/rate.rs:43-53` |

### `TaxMode`

| Item | Value |
| --- | --- |
| Shape | `enum TaxMode { Inclusive, Exclusive }` |
| Traits | `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Serialize`, `Deserialize` |
| Source | `src/rate.rs:57-62` |

### `Allocation`

| Item | Value |
| --- | --- |
| Shape | `type Allocation = Vec<Money>` |
| Source | `src/money.rs:18` |

### `DukuError`

| Item | Value |
| --- | --- |
| Shape | `enum DukuError` with 8 variants |
| Traits | `Debug`, `Error`, `PartialEq`, `Eq` |
| Source | `src/error.rs:5-47` |

### `DukupalembangServiceProvider`

| Item | Value |
| --- | --- |
| Shape | `pub struct DukupalembangServiceProvider;` |
| Implements | `ServiceProvider`; `register` adds `database/migrations` and calls `discover` |
| Source | `src/provider.rs:7-14` |

## Methods

| Method | Signature | Returns | Failures | Source |
| --- | --- | --- | --- | --- |
| `Money::add` | `fn(&self, other: &Money) -> Result<Money, DukuError>` | sum | `CurrencyMismatch`, `Overflow` | `src/money.rs:52` |
| `Money::sub` | `fn(&self, other: &Money) -> Result<Money, DukuError>` | difference | `CurrencyMismatch`, `Overflow` | `src/money.rs:59` |
| `Money::mul_quantity` | `fn(&self, quantity: i64) -> Result<Money, DukuError>` | product | `Overflow` | `src/money.rs:66` |
| `Money::mul_bps` | `fn(&self, basis_points: i64, rounding: Rounding) -> Result<Money, DukuError>` | scaled amount | `Overflow` | `src/money.rs:73` |
| `Money::tax` | `fn(&self, rate: TaxRate, mode: TaxMode, rounding: Rounding) -> Result<Money, DukuError>` | tax part | `Overflow` | `src/money.rs:84` |
| `Money::allocate` | `fn(&self, weights: &[i64]) -> Result<Allocation, DukuError>` | parts | `EmptyWeights`, `NegativeWeight`, `ZeroWeightSum`, `Overflow` | `src/money.rs:103` |
| `Money::format` | `fn(&self) -> String` | display text | none | `src/money.rs:161` |

## Example

```rust
use dukupalembang_laravel::{Currency, Money, Rounding};

let total = Money::new(10_000, Currency::idr());
let parts = total.allocate(&[1, 1, 1]).unwrap();

assert_eq!(parts.iter().map(|part| part.amount()).sum::<i64>(), total.amount());
assert_eq!(total.mul_bps(50, Rounding::HalfEven).unwrap().amount(), 50);
```

## Sources

- `src/lib.rs:23-27` — public re-exports.
- `src/currency.rs`, `src/money.rs`, `src/rate.rs`, `src/error.rs`, `src/provider.rs` — the
  signatures above.
