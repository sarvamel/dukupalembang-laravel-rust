# Recipes

Scope: complete tasks with `dukupalembang-laravel`. Version: `0.1.1` (`1e81775`).
Mirrors: `docs/usage.md`.

## Apply exclusive tax

```rust
use dukupalembang_laravel::{Currency, Money, Rounding, TaxMode, TaxRate};

let rate = TaxRate::new(1100).unwrap();
let net = Money::new(110_000, Currency::idr());
let tax = net.tax(rate, TaxMode::Exclusive, Rounding::HalfUp).unwrap();
let total = net.add(&tax).unwrap();

assert_eq!(tax.amount(), 12_100);
assert_eq!(total.format(), "IDR 122,100");
```

## Apply inclusive tax

```rust
use dukupalembang_laravel::{Currency, Money, Rounding, TaxMode, TaxRate};

let rate = TaxRate::new(1100).unwrap();
let gross = Money::new(110_000, Currency::idr());
let tax = gross.tax(rate, TaxMode::Inclusive, Rounding::HalfUp).unwrap();
let net = gross.sub(&tax).unwrap();

assert_eq!(tax.amount(), 10_901);
assert_eq!(net.amount(), 99_099);
assert_eq!(net.add(&tax).unwrap(), gross);
```

## Multiply a price by a quantity

```rust
use dukupalembang_laravel::{Currency, Money};

let unit = Money::new(25_000, Currency::idr());
let line = unit.mul_quantity(3).unwrap();

assert_eq!(line, Money::new(75_000, Currency::idr()));
```

Handle `DukuError::Overflow` when the quantity is untrusted.

## Apply a percentage

```rust
use dukupalembang_laravel::{Currency, Money, Rounding};

let subtotal = Money::new(99_990, Currency::idr());
let discount = subtotal.mul_bps(1_000, Rounding::HalfUp).unwrap();

assert_eq!(discount, Money::new(9_999, Currency::idr()));
assert_eq!(subtotal.sub(&discount).unwrap(), Money::new(89_991, Currency::idr()));
```

`mul_bps(1_000)` is 10 percent.

## Split a total across line items

```rust
use dukupalembang_laravel::{Currency, Money};

let total = Money::new(10_000, Currency::idr());
let weights = [2, 3, 5];
let parts = total.allocate(&weights).unwrap();

assert_eq!(parts.iter().map(|part| part.amount()).sum::<i64>(), total.amount());
assert_eq!(parts.len(), weights.len());
```

The remainder goes to the largest remainders, then to the lowest index.

## Store money as JSON

```rust
use dukupalembang_laravel::{Currency, Money};

let money = Money::new(1234, Currency::usd());
let json = serde_json::to_string(&money).unwrap();

assert_eq!(json, r#"{"amount":1234,"currency":{"code":"USD","exponent":2}}"#);
let decoded: Money = serde_json::from_str(&json).unwrap();
assert_eq!(decoded, money);
```

## Register the package

```rust
use laravel::Application;
use dukupalembang_laravel::DukupalembangServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(DukupalembangServiceProvider);
    })
    .create();
```

The provider registers an empty migration directory; skip it when the application does not run
package migrations (`src/provider.rs:11`).

## Sources

- `docs/usage.md` — canonical recipes.
- `src/money.rs:52-186` — the operations used above.
- `src/currency.rs:19` — currency construction.
- `src/provider.rs:11` — provider registration.
