# Architecture

The package is a value-type library inside a Laravel for Rust package shell. The domain modules
do not import the framework; the provider is the only framework-facing file.

Package `dukupalembang-laravel` `0.1.1`, commit `1e81775`.

## Module layout

```text
src/
├── lib.rs        re-exports the public surface
├── currency.rs   Currency and its validation
├── money.rs      Money, Allocation, and the arithmetic
├── rate.rs       TaxRate, Rounding, TaxMode
├── error.rs      DukuError
└── provider.rs   DukupalembangServiceProvider
```

`src/lib.rs` declares the modules and re-exports `Currency`, `DukuError`, `Money`, `Allocation`,
`DukupalembangServiceProvider`, `Rounding`, `TaxMode`, and `TaxRate` (`src/lib.rs:17-27`).

## Public surface

| Kind | Names |
| --- | --- |
| Types | `Currency`, `Money`, `TaxRate`, `Rounding`, `TaxMode` |
| Alias | `Allocation = Vec<Money>` |
| Error | `DukuError` |
| Provider | `DukupalembangServiceProvider` |

No field is public. Every constructor that can create an invalid value returns a `Result`.

## Invariants

| Invariant | Failure when broken |
| --- | --- |
| An amount is an `i64` count of minor units, never a float. | A fractional value would be lost or rounded implicitly. |
| An arithmetic operation requires equal currencies. | `add`, `sub`, and tax would mix units; the package returns `CurrencyMismatch`. |
| Every fractional result names a `Rounding` mode. | A caller could not predict the result. |
| `allocate` parts sum to the input, including for negative amounts. | A ledger would lose or gain a minor unit. |
| Inclusive tax satisfies `net + tax == amount`. | A receipt would not reconcile. |
| Overflow is checked, never wrapped. | A large value would silently change sign. |
| `Currency` accepts exactly three ASCII uppercase letters and an exponent from 0 to 3. | Formatting and arithmetic would use an unknown scale. |
| `TaxRate` accepts basis points from 0 to 10,000. | A negative or above-100-percent rate would enter the system. |

## Lifecycle

1. Construct a `Currency` with `Currency::new` or a ready-made constructor.
2. Construct a `Money` with `Money::new` or `Money::zero`.
3. Apply arithmetic, tax, allocation, and formatting.
4. Serialize with Serde when the value crosses a boundary.

The provider lifecycle is separate: `register` adds the empty migration directory and calls
`discover` (`src/provider.rs:11`). No table and no model exist.

## Concurrency and retries

The value types are plain owned data and use no shared state, lock, task, queue, or background
job. An operation either returns a value or a `DukuError`; retrying a pure arithmetic call has no
side effect. The package writes nothing, so it has no idempotency key and no retry policy.

## Boundary with Laravel for Rust

`DukupalembangServiceProvider` is the only type that references `laravel` (`src/provider.rs:1-3`).
The rest of the crate imports `serde` and `thiserror` only (`Cargo.toml`). A consumer can use the
value types without booting an application.

## Sources

- `src/lib.rs:17-27` — module declarations and re-exports.
- `src/provider.rs:11` — provider registration.
- `src/money.rs:103` — allocation algorithm.
- `src/money.rs:84` — tax computation.
- `src/currency.rs:19` — currency validation.
- `src/rate.rs:14` — tax-rate validation.
- `src/error.rs:5` — error variants.
