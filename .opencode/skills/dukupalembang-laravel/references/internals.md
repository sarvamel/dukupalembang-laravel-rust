# Internals

Scope: the model a caller needs to predict public results. Version: `0.1.1` (`1e81775`).
Mirrors: `docs/architecture.md`.

## Representation

`Money` stores `amount: i64` and `currency: Currency` (`src/money.rs:12`). `Currency` stores
`code: String` and `exponent: u8` (`src/currency.rs:12`). `TaxRate` stores `basis_points: i64`
(`src/rate.rs:8`). No field is public.

## Rounding

`divide_rounded(numerator, denominator, rounding)` works on magnitudes and applies the sign after
rounding (`src/money.rs:192`):

1. Compute `quotient` and `remainder`.
2. `Down`: never bump.
3. `Up`: bump when `remainder != 0`.
4. `HalfUp`: bump when `2 * remainder >= denominator`.
5. `HalfEven`: bump when `2 * remainder > denominator`, or when equal and the quotient is odd.
6. Reapply the sign and check `i64`.

This makes `mul_bps(50)` on 100 minor units round to 1 under `HalfUp` and 0 under `HalfEven`
(`src/money.rs:73`).

## Tax

- Exclusive: `tax = amount * bps / 10_000`, rounded once.
- Inclusive: `net = amount * 10_000 / (10_000 + bps)`, rounded once; `tax = amount - net`.

The inclusive path guarantees `net + tax == amount` because the tax is the exact remainder
(`src/money.rs:84`). The test matrix covers negative amounts, edge amounts, and all four rounding
modes (`src/money.rs:293`).

## Allocation

`allocate` uses the largest-remainder method (`src/money.rs:103`):

1. Sum weights in `i128`; reject empty, negative, and all-zero input.
2. For each weight, compute `product = |amount| * weight` and `base = product / total_weight` in
   `u128`.
3. Collect the remainders and distribute `|amount| - sum(base)` units to the largest remainders.
4. Break ties by the lowest index.
5. Apply the original sign and check `i64`.

The parts therefore sum to the input for positive and negative amounts.

## Overflow

Every arithmetic path checks the final `i64` conversion and returns `DukuError::Overflow` instead
of wrapping (`src/money.rs:52`, `src/money.rs:192`). Intermediate products use `i128` or `u128`.

## Framework boundary

`DukupalembangServiceProvider` registers the migration directory and calls `discover`
(`src/provider.rs:11`). The value modules import no `laravel` type, so they can be used without an
application. There is no state, no I/O, no background task, and no concurrency primitive.

## Sources

- `src/money.rs:103-155` — allocation.
- `src/money.rs:192-223` — `divide_rounded`.
- `src/money.rs:84` — tax branches.
- `src/money.rs:293` — inclusive invariant test.
- `src/provider.rs:11` — provider boundary.
