# Compatibility

Scope: versions, features, and drivers for `dukupalembang-laravel`. Version: `0.1.1` (`1e81775`).
Mirrors: `docs/compatibility.md`.

## Supported

| Item | Range | Evidence |
| --- | --- | --- |
| Rust | `1.99` or newer | `Cargo.toml` `rust-version` |
| Edition | 2024 | `Cargo.toml` |
| `laravel-rust` | `0.3.0` | `Cargo.toml` dependency and features |
| SQLite | `sqlite` feature | `justfile` test command |
| PostgreSQL | `postgres` feature | `justfile` `test-pg` |
| MySQL | `mysql` feature | `justfile` `test-mysql` |

## Features

| Feature | Effect | When to enable |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | Standalone build, local tests, docs.rs |
| `postgres` | `laravel-rust/database-postgres` | Standalone build against PostgreSQL |
| `mysql` | `laravel-rust/database-mysql` | Standalone build against MySQL |

An application normally does not enable these on `dukupalembang-laravel`; it selects the driver on
its own `laravel-rust` dependency.

## Database

No table is owned. The provider registers `database/migrations`, which contains only `.gitkeep`
(`src/provider.rs:11`). A migration run visits an empty directory.

## Version notes

- The crate version is `0.1.1`; `CHANGELOG.md` records `0.1.0` only. No public API change is
  documented between the two, and the source at `1e81775` exposes the surface in
  [api.md](api.md).
- No deprecation is declared in the source or changelog.

## Sources

- `Cargo.toml` — version, MSRV, edition, features, dependencies.
- `CHANGELOG.md` — release entries.
- `justfile` — test and database commands.
- `src/provider.rs:11` — migration registration.
