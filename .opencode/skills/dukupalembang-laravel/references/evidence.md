# Evidence

Scope: coverage, claims, drift, and probes behind the `dukupalembang-laravel` docs and skill.
Version: `0.1.1` (`1e81775`), analyzed `2026-12-14`.

## 1. Coverage ledger

| Path | Lines | Role | Read | Evidence use |
| --- | --- | --- | --- | --- |
| `src/lib.rs` | 27 | public entry | full | re-exports, doctest |
| `src/currency.rs` | 110 | public source | full | currency shape, validation, Serde |
| `src/money.rs` | 407 | public source | full | arithmetic, tax, allocation, formatting, tests |
| `src/rate.rs` | 82 | public source | full | tax rate, rounding, tax mode |
| `src/error.rs` | 47 | public source | full | error variants and messages |
| `src/provider.rs` | 15 | public source | full | migration registration, discovery |
| `tests/common/mod.rs` | 62 | test support | full | test application, driver switch |
| `tests/template.rs` | 8 | test | full | package boot test |
| `tests/database/migrations/0001_01_01_000000_create_users_table.rs` | 15 | test fixture | full | users table used by the harness |
| `playground/src/app.rs` | 38 | example app | full | provider wiring, smoke test |
| `playground/src/main.rs` | 9 | example app | full | entry point |
| `build.rs` | 7 | build script | full | migration rerun paths |
| `Cargo.toml` | 65 | manifest | full | version, MSRV, features, dependencies |
| `CHANGELOG.md` | 12 | release notes | full | drift check |
| `justfile` | 76 | task runner | full | local equivalents of CI commands |
| `.github/workflows/ci.yml` | 164 | CI | full | gates and database jobs |
| `database/migrations/.gitkeep` | 0 | placeholder | full | proves the migration set is empty |
| `README.md` | 332 | docs | full | audit input |
| `docs/*.md` | 573 | docs | full | written in this pass |
| `.opencode/skills/dukupalembang-laravel/**` | 568 | skill | full | written in this pass |

Summary: 11 tracked source files, 820 source lines in `src/`, `tests/`, and `playground/src/`,
100 percent read in full. Generated and unrelated files (`Cargo.lock`, `.github/ISSUE_TEMPLATE/`,
`docker/`, `LICENSE.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `SECURITY.md`) were not used as
evidence.

## 2. Evidence table

| ID | Claim | Source | Anchor | Confidence | Notes |
| --- | --- | --- | --- | --- | --- |
| E-001 | `Money` stores an `i64` minor-unit amount and a `Currency`. | public source | `src/money.rs:12-15` | CONFIRMED | private fields |
| E-002 | `Currency::new` requires three ASCII uppercase letters and an exponent from 0 to 3. | public source | `src/currency.rs:19-28` | CONFIRMED | validation before construction |
| E-003 | `TaxRate` accepts `0..=10_000` basis points. | public source | `src/rate.rs:14-19` | CONFIRMED | rejects `-1` and `10_001` in `src/rate.rs:68-75` |
| E-004 | `Rounding` has four modes and `HalfUp` is the default. | public source | `src/rate.rs:42-53` | CONFIRMED | `#[default]` on `HalfUp` |
| E-005 | Exclusive tax is `amount * bps / 10_000`, rounded once. | public source | `src/money.rs:86-89` | CONFIRMED | passes through `divide_rounded` |
| E-006 | Inclusive tax computes the net first, then returns `amount - net`. | public source | `src/money.rs:90-94` | CONFIRMED | exact remainder |
| E-007 | Inclusive tax keeps `net + tax == amount` for every rounding mode. | test + probe | `src/money.rs:293-314`, P-001 | CONFIRMED | matrix covers negative and edge amounts |
| E-008 | `allocate` uses largest remainders and the parts sum to the input. | public source + probe | `src/money.rs:103-155`, P-001 | CONFIRMED | `allocation_always_sums_to_the_total` |
| E-009 | `mul_quantity` multiplies in `i128` and rejects an `i64` overflow. | public source | `src/money.rs:66-70` | CONFIRMED | `mul_bps` uses the same check |
| E-010 | `format` prints `CODE 1,234.56` with `,` and `.` and a leading sign. | public source + test | `src/money.rs:161-173`, `src/money.rs:386-398` | CONFIRMED | IDR, USD, KWD covered |
| E-011 | `Money` serializes as `{"amount":…,"currency":{…}}`. | test | `src/money.rs:400-406` | CONFIRMED | round trip asserted |
| E-012 | The provider registers `database/migrations` and calls `discover`. | public source | `src/provider.rs:4-14` | CONFIRMED | directory holds only `.gitkeep` |
| E-013 | The crate re-exports eight public items. | public source | `src/lib.rs:23-27` | CONFIRMED | `currency`, `error`, `money`, `provider`, `rate` modules |
| E-014 | `sqlite`, `postgres`, and `mysql` only gate standalone builds. | manifest | `Cargo.toml:48-51` | CONFIRMED | comment at `Cargo.toml:46-47` |
| E-015 | Every API table row is marked `Since 0.1.0`. | changelog | `README.md:236-258`, `CHANGELOG.md:7-12` | WEAK | the changelog names the types, not each method; no per-method history exists |

Every public claim in `README.md`, `docs/`, and the skill maps to a row above. The `Since` column
is the only WEAK claim and is labelled as derived from the single release entry.

## 3. Drift table

| ID | Version | Documented | Observed | Guidance |
| --- | --- | --- | --- | --- |
| D-001 | `0.1.1` | `CHANGELOG.md` ends at `0.1.0` | `Cargo.toml:3` declares `0.1.1` | Treat the source at `1e81775` as the `0.1.1` contract; the drift is stated in README and `docs/compatibility.md`. |
| D-002 | `0.1.1` | No release tag for `0.1.1` in the checked-out history | `git log -1` is the merge commit `1e81775` | Cite the commit, not a tag, in every page header. |

## 4. Probe log

| ID | Command | Working directory | Runtime | Exit | Output | Date |
| --- | --- | --- | --- | --- | --- | --- |
| P-001 | `cargo test -p dukupalembang-laravel --all-targets --features sqlite` | `/root/project/dukupalembang-laravel-rust` | rustc 1.100.1 | 0 | 20 unit tests passed, 1 integration test passed | 2026-12-14 |
| P-002 | `cargo test -p dukupalembang-laravel --doc --features sqlite` | `/root/project/dukupalembang-laravel-rust` | rustc 1.100.1 | 0 | 1 doctest passed (`src/lib.rs:6`) | 2026-12-14 |

No PostgreSQL or MySQL probe was run: both need Docker services. The CI workflow defines those
jobs (`.github/workflows/ci.yml:55-120`), and this document does not claim a local pass for them.

## 5. Decision log

| Decision | Why | Alternative rejected |
| --- | --- | --- |
| Pin `0.1.1` at commit `1e81775` | Manifest version and checked-out HEAD agree; no `0.1.1` tag exists | Claiming a version range without a probe |
| Document the provider as optional | The value modules import no `laravel` type | Requiring a booted application for pure arithmetic |
| Mark the `Since` column WEAK | The changelog lists types once, not method-level history | Presenting inferred history as confirmed |
| Record no PostgreSQL/MySQL probe | No Docker service was started in this pass | Copying CI status as a local result |
