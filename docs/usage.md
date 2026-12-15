# Usage

Each section solves one task. The examples use `dukupalembang-laravel` `0.1.8` and can run as a
binary or a test module.

## Compute exclusive tax

Use `TaxMode::Exclusive` when the amount is net and the tax is added on top. `Money::tax` returns
the tax part, not the total (`src/money.rs:84`).

```rust
use dukupalembang_laravel::{Currency, Money, Rounding, TaxMode, TaxRate};

let rate = TaxRate::new(1100).unwrap();
let net = Money::new(110_000, Currency::idr());
let tax = net.tax(rate, TaxMode::Exclusive, Rounding::HalfUp).unwrap();

assert_eq!(tax, Money::new(12_100, Currency::idr()));
assert_eq!(net.add(&tax).unwrap().format(), "IDR 122,100");
```

## Compute inclusive tax

Use `TaxMode::Inclusive` when the amount is gross and the tax is already inside it. The package
computes the net first, then returns `gross - net`, so `net + tax == gross` holds for every
rounding mode (`src/money.rs:84`; the test matrix is `src/money.rs:293`).

```rust
use dukupalembang_laravel::{Currency, Money, Rounding, TaxMode, TaxRate};

let rate = TaxRate::new(1100).unwrap();
let gross = Money::new(110_000, Currency::idr());
let tax = gross.tax(rate, TaxMode::Inclusive, Rounding::HalfUp).unwrap();
let net = gross.sub(&tax).unwrap();

assert_eq!(tax, Money::new(10_901, Currency::idr()));
assert_eq!(net, Money::new(99_099, Currency::idr()));
assert_eq!(net.add(&tax).unwrap(), gross);
```

## Multiply by a quantity

`Money::mul_quantity` multiplies the amount by an integer. The product is computed in `i128` and
must fit `i64` (`src/money.rs:66`).

```rust
use dukupalembang_laravel::{Currency, Money};

let price = Money::new(25_000, Currency::idr());
assert_eq!(price.mul_quantity(3).unwrap(), Money::new(75_000, Currency::idr()));

let negative = Money::new(-1_250, Currency::idr());
assert_eq!(negative.mul_quantity(4).unwrap(), Money::new(-5_000, Currency::idr()));
```

## Multiply by basis points

`Money::mul_bps` applies a rate in basis points and rounds once with the mode you pass
(`src/money.rs:73`).

```rust
use dukupalembang_laravel::{Currency, Money, Rounding};

let amount = Money::new(100, Currency::idr());

assert_eq!(amount.mul_bps(50, Rounding::HalfUp).unwrap(), Money::new(1, Currency::idr()));
assert_eq!(amount.mul_bps(50, Rounding::HalfEven).unwrap(), Money::new(0, Currency::idr()));
assert_eq!(amount.mul_bps(50, Rounding::Down).unwrap(), Money::new(0, Currency::idr()));
assert_eq!(amount.mul_bps(50, Rounding::Up).unwrap(), Money::new(1, Currency::idr()));
```

## Split a total across weighted rows

`Money::allocate` applies the largest-remainder method. The parts always sum to the input, ties
go to the lowest index, and negative totals keep their sign (`src/money.rs:103`).

```rust
use dukupalembang_laravel::{Currency, Money};

let total = Money::new(10_000, Currency::idr());
let parts = total.allocate(&[1, 1, 1]).unwrap();

assert_eq!(parts, vec![
    Money::new(3_334, Currency::idr()),
    Money::new(3_333, Currency::idr()),
    Money::new(3_333, Currency::idr()),
]);
```

Weights must be non-empty, non-negative, and not all zero. The sum of the weights is computed in
`i128`.

## Format an amount

`Money::format` prefixes the currency code, groups thousands with `,`, and prints the minor unit
after `.` according to the currency exponent (`src/money.rs:161`).

```rust
use dukupalembang_laravel::{Currency, Money};

assert_eq!(Money::new(1_234_567, Currency::idr()).format(), "IDR 1,234,567");
assert_eq!(Money::new(123_456, Currency::usd()).format(), "USD 1,234.56");
assert_eq!(Money::new(-123_456, Currency::usd()).format(), "-USD 1,234.56");
assert_eq!(Money::new(1_234_567, Currency::kwd()).format(), "KWD 1,234.567");
```

## Serialize to JSON

`Money` serializes as `{"amount":<i64>,"currency":{"code":<string>,"exponent":<u8>}}`; `TaxRate`
serializes as an integer and validates on deserialization (`src/currency.rs:58`,
`src/rate.rs:7`).

```rust
use dukupalembang_laravel::{Currency, Money};

let money = Money::new(1234, Currency::usd());
let json = serde_json::to_string(&money).unwrap();

assert_eq!(json, r#"{"amount":1234,"currency":{"code":"USD","exponent":2}}"#);
assert_eq!(serde_json::from_str::<Money>(&json).unwrap(), money);
```

## Define a currency

`Currency::new` accepts three ASCII uppercase letters and an exponent from 0 to 3
(`src/currency.rs:19`).

```rust
use dukupalembang_laravel::Currency;

let sgd = Currency::new("SGD", 2).unwrap();
assert_eq!(sgd.code(), "SGD");
assert_eq!(sgd.exponent(), 2);

assert!(Currency::new("sgd", 2).is_err());
assert!(Currency::new("IDR", 4).is_err());
```

## Failure modes

| Symptom | Cause | Fix |
| --- | --- | --- |
| `CurrencyMismatch` | Two operands have different currencies. | Convert to one currency before the operation. |
| `Overflow` | The checked `i64` result does not fit. | Reduce the amount or keep the value as `i128` outside the package. |
| `InvalidTaxRate` | Basis points are outside `0..=10_000`. | Pass a rate from 0 to 100 percent. |
| `NegativeWeight` or `ZeroWeightSum` | Allocation weights are invalid. | Pass non-negative weights with at least one positive value. |

## Sources

- `src/money.rs:52-186` — arithmetic, tax, allocation, and formatting.
- `src/money.rs:293` — inclusive-tax invariant test.
- `src/rate.rs:14`, `src/rate.rs:43`, `src/rate.rs:57` — rate, rounding, and tax mode.
- `src/currency.rs:19`, `src/currency.rs:58` — currency validation and Serde.
- `src/error.rs:5` — error definitions.
