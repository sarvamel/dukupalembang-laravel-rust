# dukupalembang-laravel

Integer money, tax, and rounding primitives for [Laravel for Rust](https://crates.io/crates/laravel-rust). Amounts are `i64` minor units, tax rates are basis points, and every fractional result names its rounding mode.

## Status

| Field | Value |
| --- | --- |
| Version | `0.1.8` |
| Runtime | Rust `1.99`, edition 2024 |
| Framework | `laravel-rust` `0.3.0` with the `database` feature |
| Database | None; the provider registers an empty migration set |
| Maintenance | Experimental; the `0.x` API can change |
| License | MIT |

## What it is

`dukupalembang-laravel` is a Laravel for Rust package with framework-independent value types:

- `Currency` holds a three-letter ASCII code and an exponent from 0 to 3 (`src/currency.rs:12`).
- `Money` holds an `i64` amount in minor units and its currency (`src/money.rs:12`).
- `TaxRate` holds basis points, where `1100` is 11 percent (`src/rate.rs:8`).
- `Rounding` selects how a fractional minor unit is rounded (`src/rate.rs:43`).
- `TaxMode` selects whether tax is added to or contained in an amount (`src/rate.rs:57`).
- `Allocation` is `Vec<Money>`, the result of `Money::allocate` (`src/money.rs:18`).
- `DukuError` reports mismatched currencies, overflow, invalid rates, invalid currencies, and invalid allocation weights (`src/error.rs:5`).

`DukupalembangServiceProvider` adds the package migration directory and calls `discover`; the directory contains no schema (`src/provider.rs:11`). The domain types do not import Laravel types.

## What it is for

Use the package when an application must add, subtract, tax, multiply, split, format, or store monetary values without `f64` and without hidden rounding:

- compute the tax part of a net or gross amount and keep `net + tax == total`;
- multiply a unit price by a quantity or a basis-point rate;
- split a total across weighted rows so the parts sum to the total;
- format a value for display with the currency exponent;
- serialize a value to JSON as an integer amount.

The package does not convert currencies, parse formatted text, apply jurisdiction tax rules, or render locale-specific formats. See [Limits](#limits) and [Non-goals](#non-goals).

## Requirements

- Rust `1.99` or newer, edition 2024 (`Cargo.toml`).
- `laravel-rust` `0.3.0` as a dependency (`Cargo.toml`).
- No external service, no network call, and no package-owned table.
- A database driver only when the application runs migrations; the package does not choose one.

## Install

```toml
[dependencies]
dukupalembang-laravel = "0.1"
```

From a local checkout:

```toml
[dependencies]
dukupalembang-laravel = { path = "../dukupalembang-laravel-rust" }
```

Register the provider when the application runs package migrations:

```rust
use laravel::Application;
use dukupalembang_laravel::DukupalembangServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(DukupalembangServiceProvider);
    })
    .create();
```

The provider registers `database/migrations`, which contains no migration at this version. Registering it is optional for code that only uses the value types.

## Quick start

The example computes 11 percent tax on an exclusive subtotal and prints the total.

```rust
use dukupalembang_laravel::{Currency, Money, Rounding, TaxMode, TaxRate};

fn main() {
    let subtotal = Money::new(110_000, Currency::idr());
    let rate = TaxRate::new(1100).unwrap();
    let tax = subtotal.tax(rate, TaxMode::Exclusive, Rounding::HalfUp).unwrap();
    let total = subtotal.add(&tax).unwrap();

    println!("{}", total.format());
    assert_eq!(tax, Money::new(12_100, Currency::idr()));
}
```

Run it with `cargo run`. Expected output:

```text
IDR 122,100
```

## Core concepts

### Minor unit

`Money::new(1250, Currency::usd())` is 12.50 USD, not 1,250 USD (`src/money.rs:22`). The amount is always an integer. `Currency::exponent` is the number of digits `Money::format` prints after the decimal separator (`src/money.rs:161`).

### Basis point

`TaxRate` and `Money::mul_bps` use basis points: `1` is 0.01 percent, `1100` is 11 percent, and `10_000` is 100 percent (`src/rate.rs:14`, `src/money.rs:73`). `TaxRate::new` rejects values outside `0..=10_000`.

### Explicit rounding

Every operation that can produce a fractional minor unit takes a `Rounding` value (`src/rate.rs:43`):

| Mode | Rule |
| --- | --- |
| `HalfUp` | Round half away from zero. This is the `Default`. |
| `HalfEven` | Round half to the nearest even minor unit. |
| `Down` | Truncate toward zero. |
| `Up` | Round away from zero when a remainder exists. |

`Rounding::default()` is `HalfUp`, but no package operation applies a default without the caller passing it.

### Inclusive and exclusive tax

`TaxMode::Exclusive` treats the amount as net and adds the tax on top. `TaxMode::Inclusive` treats the amount as gross, so `Money::tax` returns the tax contained in it and `net = amount - tax` (`src/money.rs:84`).

## Usage

### Compute exclusive tax

`Money::tax` returns the tax part. Add it to the net amount to get the gross total.

```rust
use dukupalembang_laravel::{Currency, Money, Rounding, TaxMode, TaxRate};

let rate = TaxRate::new(1100).unwrap();
let net = Money::new(110_000, Currency::idr());
let tax = net.tax(rate, TaxMode::Exclusive, Rounding::HalfUp).unwrap();

assert_eq!(tax, Money::new(12_100, Currency::idr()));
assert_eq!(net.add(&tax).unwrap().format(), "IDR 122,100");
```

### Compute inclusive tax

With `TaxMode::Inclusive`, the returned value is the tax already inside the gross amount. Subtracting it produces the net, and the two parts always add back to the gross amount for every rounding mode tested in `src/money.rs` (`src/money.rs:293`).

```rust
use dukupalembang_laravel::{Currency, Money, Rounding, TaxMode, TaxRate};

let rate = TaxRate::new(1100).unwrap();
let gross = Money::new(110_000, Currency::idr());
let included = gross.tax(rate, TaxMode::Inclusive, Rounding::HalfUp).unwrap();
let net = gross.sub(&included).unwrap();

assert_eq!(included, Money::new(10_901, Currency::idr()));
assert_eq!(net, Money::new(99_099, Currency::idr()));
assert_eq!(net.add(&included).unwrap(), gross);
```

### Multiply by quantity or basis points

`mul_quantity` multiplies by an integer and rejects a result that does not fit `i64`. `mul_bps` multiplies by basis points and rounds once.

```rust
use dukupalembang_laravel::{Currency, Money, Rounding};

let price = Money::new(25_000, Currency::idr());
assert_eq!(price.mul_quantity(3).unwrap(), Money::new(75_000, Currency::idr()));

let amount = Money::new(100, Currency::idr());
assert_eq!(amount.mul_bps(50, Rounding::HalfUp).unwrap(), Money::new(1, Currency::idr()));
assert_eq!(amount.mul_bps(50, Rounding::HalfEven).unwrap(), Money::new(0, Currency::idr()));
```

### Split a total across rows

`Money::allocate` uses the largest-remainder method. The parts always sum to the original amount, including for negative amounts (`src/money.rs:103`). Ties go to the lowest index.

```rust
use dukupalembang_laravel::{Currency, Money};

let total = Money::new(10_000, Currency::idr());
let parts = total.allocate(&[1, 1, 1]).unwrap();

assert_eq!(parts.len(), 3);
assert_eq!(parts[0].amount(), 3_334);
assert_eq!(parts[1].amount(), 3_333);
assert_eq!(parts[2].amount(), 3_333);
assert_eq!(parts.iter().map(|part| part.amount()).sum::<i64>(), total.amount());
```

Weights must be non-empty, non-negative, and not all zero. The sum of the weights is computed in `i128`.

### Format and serialize

`format` separates thousands with `,` and the minor unit with `.`, and places a negative sign before the currency code (`src/money.rs:161`).

```rust
use dukupalembang_laravel::{Currency, Money};

assert_eq!(Money::new(1_234_567, Currency::idr()).format(), "IDR 1,234,567");
assert_eq!(Money::new(123_456, Currency::usd()).format(), "USD 1,234.56");
assert_eq!(Money::new(-123_456, Currency::usd()).format(), "-USD 1,234.56");
assert_eq!(Money::new(1_234_567, Currency::kwd()).format(), "KWD 1,234.567");
```

`Money`, `Currency`, `TaxRate`, `Rounding`, and `TaxMode` implement Serde. `Money` serializes as an object with `amount` and `currency`; `TaxRate` serializes as an integer.

```rust
use dukupalembang_laravel::{Currency, Money};

let json = serde_json::to_string(&Money::new(1234, Currency::usd())).unwrap();
assert_eq!(json, r#"{"amount":1234,"currency":{"code":"USD","exponent":2}}"#);
```

### Define another currency

`Currency::new` accepts three ASCII uppercase letters and an exponent from 0 to 3. `Currency::idr`, `usd`, and `kwd` are ready-made constructors.

```rust
use dukupalembang_laravel::Currency;

let sgd = Currency::new("SGD", 2).unwrap();
assert_eq!(sgd.code(), "SGD");
assert_eq!(sgd.exponent(), 2);

assert!(Currency::new("sgd", 2).is_err());
assert!(Currency::new("IDR", 4).is_err());
```

## API

| Name | Kind | Signature | Result | Failures | Since | Source |
| --- | --- | --- | --- | --- | --- | --- |
| `Currency::new` | constructor | `fn(impl Into<String>, u8) -> Result<Currency, DukuError>` | currency | `InvalidCurrencyCode`, `InvalidCurrencyExponent` | 0.1.0 | `src/currency.rs:19` |
| `Currency::idr` | constructor | `fn() -> Currency` | IDR, exponent 0 | none | 0.1.0 | `src/currency.rs:31` |
| `Currency::usd` | constructor | `fn() -> Currency` | USD, exponent 2 | none | 0.1.0 | `src/currency.rs:36` |
| `Currency::kwd` | constructor | `fn() -> Currency` | KWD, exponent 3 | none | 0.1.0 | `src/currency.rs:41` |
| `Currency::code` | accessor | `fn(&self) -> &str` | code | none | 0.1.0 | `src/currency.rs:46` |
| `Currency::exponent` | accessor | `fn(&self) -> u8` | exponent | none | 0.1.0 | `src/currency.rs:51` |
| `Money::new` | constructor | `fn(i64, Currency) -> Money` | amount | none | 0.1.0 | `src/money.rs:22` |
| `Money::zero` | constructor | `fn(Currency) -> Money` | zero amount | none | 0.1.0 | `src/money.rs:27` |
| `Money::amount` | accessor | `fn(&self) -> i64` | minor units | none | 0.1.0 | `src/money.rs:32` |
| `Money::currency` | accessor | `fn(&self) -> &Currency` | currency | none | 0.1.0 | `src/money.rs:37` |
| `Money::is_zero` | predicate | `fn(&self) -> bool` | `true` at zero | none | 0.1.0 | `src/money.rs:42` |
| `Money::is_negative` | predicate | `fn(&self) -> bool` | `true` below zero | none | 0.1.0 | `src/money.rs:47` |
| `Money::add` | arithmetic | `fn(&self, &Money) -> Result<Money, DukuError>` | sum | `CurrencyMismatch`, `Overflow` | 0.1.0 | `src/money.rs:52` |
| `Money::sub` | arithmetic | `fn(&self, &Money) -> Result<Money, DukuError>` | difference | `CurrencyMismatch`, `Overflow` | 0.1.0 | `src/money.rs:59` |
| `Money::mul_quantity` | arithmetic | `fn(&self, i64) -> Result<Money, DukuError>` | product | `Overflow` | 0.1.0 | `src/money.rs:66` |
| `Money::mul_bps` | arithmetic | `fn(&self, i64, Rounding) -> Result<Money, DukuError>` | scaled amount | `Overflow` | 0.1.0 | `src/money.rs:73` |
| `Money::tax` | arithmetic | `fn(&self, TaxRate, TaxMode, Rounding) -> Result<Money, DukuError>` | tax part | `Overflow` | 0.1.0 | `src/money.rs:84` |
| `Money::allocate` | arithmetic | `fn(&self, &[i64]) -> Result<Allocation, DukuError>` | parts | `EmptyWeights`, `NegativeWeight`, `ZeroWeightSum`, `Overflow` | 0.1.0 | `src/money.rs:103` |
| `Money::format` | formatting | `fn(&self) -> String` | display text | none | 0.1.0 | `src/money.rs:161` |
| `TaxRate::new` | constructor | `fn(i64) -> Result<TaxRate, DukuError>` | rate | `InvalidTaxRate` | 0.1.0 | `src/rate.rs:14` |
| `TaxRate::basis_points` | accessor | `fn(TaxRate) -> i64` | basis points | none | 0.1.0 | `src/rate.rs:22` |

`Allocation` is an alias for `Vec<Money>` (`src/money.rs:18`). `Money` implements `Display` and writes the same text as `format` (`src/money.rs:186`).

## Configuration

The package reads no configuration key and no environment variable. The only build choices are the driver features used for standalone builds, tests, and docs.rs:

| Feature | Effect |
| --- | --- |
| `sqlite` | Enables `laravel-rust/database-sqlite`. |
| `postgres` | Enables `laravel-rust/database-postgres`. |
| `mysql` | Enables `laravel-rust/database-mysql`. |

The application selects its driver on its own `laravel-rust` dependency (`Cargo.toml`). The package does not use the driver in any money operation.

## Errors

Every failure returns `DukuError`. See [docs/errors.md](docs/errors.md) for the full table.

| Error | Cause | Retryable | Recovery |
| --- | --- | --- | --- |
| `CurrencyMismatch` | Operands use different currencies. | No | Convert to one currency before the operation. |
| `Overflow` | A checked `i64` result does not fit. | No | Reduce the amount or use a wider external representation. |
| `EmptyWeights` | `allocate` receives an empty slice. | No | Pass at least one weight. |
| `NegativeWeight` | A weight is below zero. | No | Pass non-negative weights. |
| `ZeroWeightSum` | Every weight is zero. | No | Pass at least one positive weight. |
| `InvalidCurrencyCode` | The code is not three ASCII uppercase letters. | No | Use a valid code. |
| `InvalidCurrencyExponent` | The exponent is above 3. | No | Use 0, 1, 2, or 3. |
| `InvalidTaxRate` | Basis points are outside `0..=10_000`. | No | Use a rate from 0 to 100 percent. |

## Limits

- Amounts are `i64` minor units: `-9,223,372,036,854,775,808` to `9,223,372,036,854,775,807` (`src/money.rs:12`).
- Tax rates are `0..=10_000` basis points; the package rejects negative rates and rates above 100 percent (`src/rate.rs:14`).
- `mul_quantity` and `mul_bps` compute in `i128` and fail with `Overflow` when the result does not fit `i64` (`src/money.rs:66`).
- `allocate` accepts non-negative `i64` weights and sums them in `i128` (`src/money.rs:103`).
- `format` always uses `,` for thousands and `.` for the minor unit; there is no locale option.
- There is no rounding to a currency-specific increment such as the nearest 100 rupiah.
- There is no exchange rate and no conversion between currencies.
- There is no table and no migration that creates a schema.

## Compatibility

| Consumer | Supported | Tested | Notes |
| --- | --- | --- | --- |
| Rust | `1.99` or newer | CI MSRV job | Edition 2024 |
| `laravel-rust` | `0.3.0` | dependency manifest | `database` feature |
| SQLite | `sqlite` feature | test suite | in-memory locally |
| PostgreSQL | `postgres` feature | test suite | `TEST_DATABASE_URL` in CI |
| MySQL | `mysql` feature | test suite | `TEST_DATABASE_URL` in CI |

The repository has no `0.1.1` changelog entry although `Cargo.toml` declares `0.1.1`; the API surface at `0.1.1` is the one documented here. The [changelog](CHANGELOG.md) records `0.1.0`.

## Non-goals

- Not a tax engine: it does not know jurisdiction rules, exemptions, or regional rates.
- Not a storage layer: it defines no table, column, or schema migration.
- Not a parser: it does not read text such as `"Rp 12.500"` into `Money`.
- Not an exchange-rate library: it does not fetch or store rates.
- Not a locale formatter: it does not follow `Intl` or per-country currency display rules.
- Not a general decimal type: the exponent is 0 to 3 and the amount is always a minor unit.

## Documentation

- [Introduction](docs/introduction.md): identity, model, and first use.
- [Installation](docs/installation.md): dependency, provider, migrations, and verification.
- [Usage](docs/usage.md): tax, multiplication, allocation, formatting, and serialization.
- [Architecture](docs/architecture.md): module layout, invariants, and public surface.
- [Errors](docs/errors.md): every `DukuError` variant.
- [Compatibility](docs/compatibility.md): versions, drivers, and features.

## License

MIT. The full text is in [LICENSE.md](LICENSE.md). Repository: <https://github.com/sarvamel/dukupalembang-laravel-rust>.
