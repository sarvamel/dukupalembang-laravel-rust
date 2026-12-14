# Installation

This page adds `dukupalembang-laravel` to a Laravel for Rust application and proves the package
boots.

Package `dukupalembang-laravel` `0.1.1`, commit `1e81775`, Rust `1.99`.

## Before you start

- Rust `1.99` or newer, edition 2024.
- `laravel-rust` `0.3.0` in the application.
- No external service and no database schema from this package.

## Add the dependency

From crates.io:

```toml
[dependencies]
dukupalembang-laravel = "0.1"
```

From a sibling checkout:

```toml
[dependencies]
dukupalembang-laravel = { path = "../dukupalembang-laravel-rust" }
```

The crate features `sqlite`, `postgres`, and `mysql` exist so the package can build, test, and
publish on its own. The application chooses its own driver on its `laravel-rust` dependency
(`Cargo.toml`).

## Register the provider

The provider is optional when the application only uses the value types. Register it when the
application runs package migrations:

```rust
use laravel::Application;
use dukupalembang_laravel::DukupalembangServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(DukupalembangServiceProvider);
    })
    .create();
```

`DukupalembangServiceProvider::register` adds `database/migrations` and calls `discover`
(`src/provider.rs:11`). The directory contains only `.gitkeep` at this version, so no table is
created.

## Run migrations

If the application already runs migrations, no extra command is needed for this package. A
`laravel migrate` run visits an empty migration directory.

## Verify

Run the package suite from the package root:

```sh
cargo test -p dukupalembang-laravel --all-targets --features sqlite
cargo test -p dukupalembang-laravel --doc --features sqlite
```

Expected: the unit tests in `src/` and the doctest in `src/lib.rs` pass.

## If it fails

| Symptom | Cause | Fix |
| --- | --- | --- |
| `no matching package named laravel-rust` | The application has no `laravel-rust` dependency. | Add `laravel-rust = "0.3.0"`. |
| The application builds but migrations do not run | The provider is not registered. | Add `DukupalembangServiceProvider` to the provider list. |
| A driver error at build time | No database feature is enabled on the application's `laravel-rust`. | Enable `database-sqlite`, `database-postgres`, or `database-mysql`. |

## Next

Read [Usage](usage.md) for tax, multiplication, allocation, and formatting.

## Sources

- `Cargo.toml` — package version, features, dependencies.
- `src/lib.rs:1-20` — crate docs and provider example.
- `src/provider.rs:11` — migration registration and discovery.
- `database/migrations/.gitkeep` — empty migration set.
- `justfile` — the test commands.
