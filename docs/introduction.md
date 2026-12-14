# Introduction

`dukupalembang-laravel` provides integer money, tax, and rounding primitives for
[Laravel for Rust](https://crates.io/crates/laravel-rust). It answers four questions without a
floating-point value:

1. How many minor units does an amount hold?
2. How much tax is inside or on top of that amount?
3. How are fractional minor units rounded?
4. How does a total split across weighted rows without losing a unit?

Package `dukupalembang-laravel` `0.1.1`, commit `1e81775`, Rust `1.99`, analyzed `2026-12-14`.

## Who this is for

Use the package when you build a checkout, invoice, ledger, receipt, or report and the
application must keep money exact. The reader is expected to know Rust and the
[`laravel-rust`](https://crates.io/crates/laravel-rust) `0.3.0` application builder.

## The model

- `Currency`: a three-letter ASCII code and an exponent from 0 to 3 (`src/currency.rs:12`).
- `Money`: an `i64` amount in minor units and its `Currency` (`src/money.rs:12`).
- `TaxRate`: basis points from 0 to 10,000 (`src/rate.rs:8`).
- `Rounding`: `HalfUp`, `HalfEven`, `Down`, or `Up` (`src/rate.rs:43`).
- `TaxMode`: `Inclusive` or `Exclusive` (`src/rate.rs:57`).
- `DukuError`: the single error type (`src/error.rs:5`).

The types do not depend on Laravel. The only framework type is
`DukupalembangServiceProvider`, which registers an empty migration directory
(`src/provider.rs:7`).

## When not to use it

- The application needs currency conversion; this package has no exchange rate.
- The application needs country-specific tax rules; this package only applies a rate you supply.
- The application needs locale formatting; `Money::format` uses one fixed separator style.
- The application needs a decimal type with an arbitrary scale; the exponent is limited to 0 to 3.

## First call

```rust
use dukupalembang_laravel::{Currency, Money, Rounding, TaxMode, TaxRate};

let subtotal = Money::new(110_000, Currency::idr());
let rate = TaxRate::new(1100).unwrap();
let tax = subtotal.tax(rate, TaxMode::Exclusive, Rounding::HalfUp).unwrap();

assert_eq!(tax.amount(), 12_100);
assert_eq!(subtotal.add(&tax).unwrap().format(), "IDR 122,100");
```

See [Installation](installation.md) for the dependency and provider setup, and
[Usage](usage.md) for the task recipes.

## Sources

- `src/currency.rs:12` — `Currency` fields and validation.
- `src/money.rs:12` — `Money` fields.
- `src/rate.rs:8`, `src/rate.rs:43`, `src/rate.rs:57` — `TaxRate`, `Rounding`, `TaxMode`.
- `src/error.rs:5` — `DukuError`.
- `src/provider.rs:7` — the service provider.
- `src/money.rs:84` — `Money::tax`.
