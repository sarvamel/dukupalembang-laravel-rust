# dukupalembang-laravel

`dukupalembang-laravel` menyediakan tipe uang, pajak, dan pembulatan untuk package
Laravel for Rust.

Provider `DukupalembangServiceProvider` mendaftarkan migrasi kosong. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use dukupalembang_laravel::DukupalembangServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(DukupalembangServiceProvider);
    })
    .create();
```

## Tipe utama

- `Currency` dan `Money` menyimpan jumlah integer dalam minor unit.
- `TaxRate`, `TaxMode`, dan `Rounding` membuat perhitungan pajak eksplisit.
- `Money::allocate` membagi jumlah ke baris dengan metode largest remainder dan
  menjamin jumlah bagian sama dengan total.
- `DukuError` melaporkan mata uang tidak cocok, overflow, dan bobot alokasi tidak valid.

Contoh:

```rust
use dukupalembang_laravel::{Currency, Money, Rounding};

let price = Money::new(25_000, Currency::idr());
let total = price.mul_quantity(3).unwrap();

assert_eq!(total, Money::new(75_000, Currency::idr()));
assert_eq!(total.format(), "IDR 75,000");
```

## Instalasi

Crate tersedia di crates.io:

```toml
[dependencies]
dukupalembang-laravel = "0.1"
```

Daftarkan `DukupalembangServiceProvider` seperti di `docs/installation.md`.

Pembulatan memakai `Rounding` yang dipilih pemanggil. Tidak ada pembulatan diam-diam
dan tidak ada `f64`.
