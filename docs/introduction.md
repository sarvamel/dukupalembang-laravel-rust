# dukupalembang-laravel

`dukupalembang-laravel` menyediakan money, tax, and rounding primitives untuk aplikasi Laravel for Rust.

Provider `DukuPalembangServiceProvider` mendaftarkan migrasi package. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use dukupalembang_laravel::DukuPalembangServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(DukuPalembangServiceProvider);
    })
    .create();
```
