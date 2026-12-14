---
name: dukupalembang-laravel
description: Use when adding integer money, tax, or rounding to a Laravel for Rust application with dukupalembang-laravel 0.1.1: compute exclusive or inclusive tax, multiply by quantity or basis points, allocate a total across weighted rows, format or serialize money.
---

# dukupalembang-laravel usage

Package `dukupalembang-laravel` `0.1.1` (commit `1e81775`), Rust `1.99`, analyzed `2026-12-14`.

## 1. Scope

Use this skill when a Laravel for Rust `0.3.0` application needs exact money arithmetic and the
amount must not use `f64`. The package supplies `Currency`, `Money`, `TaxRate`, `Rounding`,
`TaxMode`, and `DukuError`.

Do not use it for currency conversion, jurisdiction tax rules, locale formatting, parsing
formatted text, or decimal scales above 3. Those are outside the package.

## 2. Fast path

1. Install `dukupalembang-laravel = "0.1"` and keep `laravel-rust = "0.3.0"` in the application.
2. Register `DukupalembangServiceProvider` only when the application runs package migrations. The
   migration directory is empty (`src/provider.rs:11`).
3. Build values from integer minor units: `Money::new(110_000, Currency::idr())`.
4. Pass a `Rounding` mode to every call that can produce a fraction (`src/money.rs:73`,
   `src/money.rs:84`).
5. Verify with `cargo test -p dukupalembang-laravel --all-targets --features sqlite`.

```rust
use dukupalembang_laravel::{Currency, Money, Rounding, TaxMode, TaxRate};

let rate = TaxRate::new(1100).unwrap();
let net = Money::new(110_000, Currency::idr());
let tax = net.tax(rate, TaxMode::Exclusive, Rounding::HalfUp).unwrap();

assert_eq!(tax, Money::new(12_100, Currency::idr()));
assert_eq!(net.add(&tax).unwrap().format(), "IDR 122,100");
```

## 3. Non-negotiable rules

- Amounts are `i64` minor units. Never pass a major-unit value such as `1100` for 1,100 IDR when
  you mean 11.00 IDR; `Currency::idr` has exponent 0, `Currency::usd` has 2 (`src/currency.rs:31`).
- Both operands of `add`, `sub`, and `tax` must use the same `Currency`; otherwise the call returns
  `DukuError::CurrencyMismatch` (`src/money.rs:52`).
- Always pass an explicit `Rounding`; the package has a default but no operation applies it for
  you (`src/rate.rs:43`).
- Treat `Money::tax` as the tax part, not the total. Add it for exclusive tax; subtract it from the
  gross amount for inclusive tax (`src/money.rs:84`).
- Use `Money::allocate` when a total must split without losing a minor unit. Do not divide with
  `f64` and round each row (`src/money.rs:103`).
- Keep `laravel-rust` at `0.3.0`; the package manifest requires it (`Cargo.toml`).

## 4. Footguns

- **Mixed currencies:** `Money::new(100, Currency::idr()).add(&Money::new(100, Currency::usd()))`
  fails. Convert first or keep one currency per operation.
- **Inclusive tax is not `amount * rate`:** the package computes the net first so
  `net + tax == amount` holds. Use `sub` to get the net (`src/money.rs:84`).
- **`format` is display-only:** there is no parser. Do not round-trip user input through
  `format`.
- **`allocate` rejects all-zero and negative weights:** handle `EmptyWeights`,
  `NegativeWeight`, and `ZeroWeightSum` before calling (`src/money.rs:103`).
- **Driver features are not package config:** `sqlite`, `postgres`, and `mysql` only let the crate
  build alone. The application selects its driver on its own `laravel-rust` dependency.
- **Overflow is an error, not a wrap:** checked arithmetic returns `DukuError::Overflow`
  (`src/money.rs:52`).

## 5. Reference map

| Need | Read |
| --- | --- |
| Signatures, returns, failures | [references/api.md](references/api.md) |
| Task recipes | [references/recipes.md](references/recipes.md) |
| Errors and integration pitfalls | [references/errors-and-pitfalls.md](references/errors-and-pitfalls.md) |
| Rounding and allocation model | [references/internals.md](references/internals.md) |
| Versions, drivers, features | [references/compatibility.md](references/compatibility.md) |
| Coverage, drift, probes | [references/evidence.md](references/evidence.md) |
| Canonical docs | [../../../docs/introduction.md](../../../docs/introduction.md), [../../../docs/usage.md](../../../docs/usage.md) |

## 6. Verification

Run from the package root:

```sh
cargo test -p dukupalembang-laravel --all-targets --features sqlite
cargo test -p dukupalembang-laravel --doc --features sqlite
```

Expected: the unit tests and the lib doctest pass. For an application integration, assert one
known value, for example `Money::new(100, Currency::idr()).mul_bps(50, Rounding::HalfUp)` equals
`Money::new(1, Currency::idr())` (`src/money.rs:73`).
