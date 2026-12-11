# dukupalembang-laravel-rust

Package Laravel for Rust untuk uang, pajak, dan pembulatan pada backend kafe `kedondongmasam`.

- Crate: `dukupalembang-laravel`
- Provider: `DukuPalembangServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Test

```sh
cargo test -p dukupalembang-laravel --all-targets --features sqlite
cargo clippy -p dukupalembang-laravel --all-targets --features sqlite -- -D warnings
```
