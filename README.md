# dukupalembang-laravel-rust

Package Laravel for Rust untuk uang, pajak, dan pembulatan pada backend kafe `kedondongmasam`.

- Crate: `dukupalembang-laravel`
- Provider: `DukuPalembangServiceProvider`, mendaftarkan migrasi kosong
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Tipe

- `Currency`: kode tiga huruf dan exponent 0 sampai 3.
- `Money`: jumlah integer dalam minor unit dan mata uang.
- `TaxRate`: tarif dalam basis poin, misalnya 1100 untuk 11 persen.
- `Rounding`: `HalfUp`, `HalfEven`, `Down`, `Up`.
- `TaxMode`: `Inclusive`, `Exclusive`.
- `DukuError`: error mata uang, overflow, dan alokasi.

```rust
use dukupalembang_laravel::{Currency, Money, Rounding, TaxMode, TaxRate};

let total = Money::new(110_000, Currency::idr());
let rate = TaxRate::new(1100).unwrap();
let tax = total.tax(rate, TaxMode::Exclusive, Rounding::HalfUp).unwrap();

assert_eq!(tax, Money::new(12_100, Currency::idr()));
assert_eq!(total.add(&tax).unwrap().format(), "IDR 122,100");
```

`Money::allocate` membagi diskon proporsional dan selalu menjumlah tepat sama dengan
total. Pembulatan selalu eksplisit; tidak ada `f64`.

## Test

```sh
cargo test -p dukupalembang-laravel --all-targets --features sqlite
cargo clippy -p dukupalembang-laravel --all-targets --features sqlite -- -D warnings
```
