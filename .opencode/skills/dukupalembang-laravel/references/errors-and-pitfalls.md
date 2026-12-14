# Errors and pitfalls

Scope: failure modes of `dukupalembang-laravel` and integration mistakes. Version: `0.1.1`
(`1e81775`). Mirrors: `docs/errors.md`.

## Error contract

`DukuError` is the only error type. Match on the variant, not on the `Display` message
(`src/error.rs:5`). The package has no error code and no HTTP status.

| Variant | Trigger | Recovery | Source |
| --- | --- | --- | --- |
| `CurrencyMismatch` | `add`, `sub`, or tax operands use different currencies. | Convert to one currency. | `src/error.rs:8` |
| `Overflow` | A checked `i64` result does not fit. | Reduce the value or keep it wider outside the package. | `src/error.rs:16` |
| `EmptyWeights` | `allocate` receives `&[]`. | Pass at least one weight. | `src/error.rs:19` |
| `NegativeWeight` | A weight is below zero. | Pass non-negative weights. | `src/error.rs:22` |
| `ZeroWeightSum` | All weights are zero. | Pass at least one positive weight. | `src/error.rs:28` |
| `InvalidCurrencyCode` | Code is not three ASCII uppercase letters. | Use a code such as `IDR`. | `src/error.rs:31` |
| `InvalidCurrencyExponent` | Exponent is above 3. | Use 0 to 3. | `src/error.rs:37` |
| `InvalidTaxRate` | Basis points are outside `0..=10_000`. | Use 0 to 100 percent. | `src/error.rs:43` |

## Pitfalls

### Treating `tax` as a total

`Money::tax` returns the tax part. For exclusive tax, add it to the net. For inclusive tax, the
gross already contains it and `gross - tax` is the net (`src/money.rs:84`).

### Mixing currencies in a chain

Every `add`, `sub`, and `tax` checks currency equality first. Convert at the boundary and keep one
currency through the calculation (`src/money.rs:52`).

### Assuming a default rounding mode is applied

`Rounding::default()` is `HalfUp`, but each operation takes an explicit mode. If you pass
`Rounding::Down`, a value of 0.5 minor units becomes 0 (`src/money.rs:73`).

### Using `f64` outside the package

The type is exact only while the value stays integer. Do not multiply `amount()` by a float and
cast back; use `mul_bps` or `mul_quantity` (`src/money.rs:66`).

### Allocating with zero or negative weights

`allocate` rejects an empty slice, a negative weight, and an all-zero weight sum. Validate custom
weights before the call (`src/money.rs:103`).

### Expecting locale formatting

`format` always uses `,` for thousands and `.` for the minor unit. Do not use it as a localized
display layer or as a parser (`src/money.rs:161`).

### Expecting a table

The provider registers `database/migrations`, which contains only `.gitkeep`. Do not look for a
`dukupalembang_*` table (`src/provider.rs:11`).

## Sources

- `src/error.rs:5-47` — all variants.
- `src/money.rs:52-186` — failure sites and formatting.
- `docs/errors.md` — the long-form table.
