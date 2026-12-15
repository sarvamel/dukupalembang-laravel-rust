# Compatibility

Package `dukupalembang-laravel` `0.1.8`, commit `1e81775`, analyzed `2026-12-14`.

## Supported versions

| Item | Range | Status |
| --- | --- | --- |
| Rust | `1.99` or newer | supported |
| Edition | 2024 | required |
| `laravel-rust` | `0.3.0` | required |
| SQLite | `sqlite` feature | tested locally and in CI |
| PostgreSQL | `postgres` feature | tested in CI |
| MySQL | `mysql` feature | tested in CI |

The MSRV and edition come from `Cargo.toml`. CI runs an MSRV job, and the PostgreSQL and MySQL
jobs set `TEST_DATABASE_URL` (`.github/workflows/ci.yml`); the `justfile` has local equivalents
(`justfile:13-20`).

## Peer dependencies

| Dependency | Range | Required | Use |
| --- | --- | --- | --- |
| `laravel-rust` | `0.3.0` | Yes | The package is a Laravel for Rust package; the provider uses its registrar. |
| `serde` | `1` | Yes | Derives for the value types. |
| `thiserror` | `2` | Yes | `DukuError` implementation. |

## Features

| Feature | Effect | Used by |
| --- | --- | --- |
| `sqlite` | Enables `laravel-rust/database-sqlite`. | Standalone build, tests, docs.rs. |
| `postgres` | Enables `laravel-rust/database-postgres`. | Standalone build and CI database job. |
| `mysql` | Enables `laravel-rust/database-mysql`. | Standalone build and CI database job. |

An application does not need these features on `dukupalembang-laravel`; it selects the driver on
its own `laravel-rust` dependency.

## Database support

The package owns no table. `database/migrations/` contains only `.gitkeep`, and the provider
registers that empty directory (`src/provider.rs:11`). Driver support matters only because the
package is part of the `laravel-rust` ecosystem and its test harness boots an application.

## Deprecations

None at `0.1.1`. The changelog records only `0.1.0`; the `0.1.1` manifest version has no matching
changelog entry. Treat the source and this documentation as the `0.1.1` contract and check
`CHANGELOG.md` for the next release.

## Migrations between versions

### `0.1.0` to `0.1.1`

No public API change is documented in the repository. The type and method list in
[Usage](usage.md) matches `Cargo.toml` version `0.1.1` and the source at commit `1e81775`.

## Sources

- `Cargo.toml` — version, edition, MSRV, features, dependencies.
- `CHANGELOG.md` — release notes.
- `justfile` — CI-equivalent commands.
- `src/provider.rs:11` — migration registration.
- `database/migrations/.gitkeep` — empty schema.
