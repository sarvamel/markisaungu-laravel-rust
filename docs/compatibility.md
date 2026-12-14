# Compatibility

This page records the versions, peer dependencies, drivers, and known documentation drifts for
`markisaungu-laravel` `0.1.1` (commit `79a2c18`, no tag).

## Supported versions

| Package | Runtime | Platform | Status |
| --- | --- | --- | --- |
| `0.1.1` | Rust 1.99 or newer, edition 2024 | Linux CI; any platform the framework supports | Supported |
| `0.1.0` | Not analyzed in this pass | Not tested | Untested |

Only `0.1.1` was analyzed; no API claims are made for `0.1.0`. The manifest declares
`version = "0.1.1"`, `edition = "2024"`, and `rust-version = "1.99"`
(`Cargo.toml:3-5`). CI has a dedicated MSRV job on Rust `1.99.0`
(`.github/workflows/ci.yml:137-153`).

## Peer dependencies

| Dependency | Range in manifest | Resolved at analysis | Required |
| --- | --- | --- | --- |
| `laravel-rust` | `0.3.0` | `0.3.0` (`Cargo.lock:1694-1697`) | Yes |
| `salakbali-laravel` | `0.1.0` | `0.1.0` (`Cargo.lock:3127-3130`) | Yes, for enrollment and contact lookup |
| `dukupalembang-laravel` | `0.1.0` | `0.1.0` (`Cargo.lock:807-810`) | Yes, for `TaxRate` |
| `serde` | `1` | Not pinned in this page | Yes, build dependency |
| `serde_json` | `1` | Not pinned in this page | Yes, tier benefits |
| `thiserror` | `2` | Not pinned in this page | Yes, error derive |

Source: `Cargo.toml:41-47`.

`laravel-rust` uses caret semantics, so the application may resolve a newer `0.3.x`. The
lockfile pins `0.3.0` at this commit. The package disables default features on `laravel-rust`
and enables only `database` (`Cargo.toml:42`); the application chooses the driver.

## Driver features

| Feature | Enables | Purpose |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | Build and test the crate on its own |
| `postgres` | `laravel-rust/database-postgres` | Build and test the crate on its own |
| `mysql` | `laravel-rust/database-mysql` | Build and test the crate on its own |

The features do not choose the application's driver. They exist so `cargo publish` and docs.rs
can build the crate (`Cargo.toml:49-54`). docs.rs uses `sqlite` (`Cargo.toml:56-57`).

The test harness selects the driver from `TEST_DATABASE_URL`: a URL starting with `postgres`
uses PostgreSQL, one starting with `mysql` or `mariadb` uses MySQL, anything else uses SQLite in
memory (`tests/common/mod.rs:15-28`).

## CI matrix

| Job | Runs | Source |
| --- | --- | --- |
| Test (SQLite) | `cargo fmt`, `cargo clippy -D warnings`, tests, doctests, `cargo check --all-features`, rustdoc, `cargo publish --dry-run` | `.github/workflows/ci.yml:20-53` |
| Test (PostgreSQL) | Tests and doctests with `--features postgres` against `postgres:18-alpine` | `.github/workflows/ci.yml:55-86` |
| Test (MySQL) | Tests and doctests with `--features mysql` against `mysql:8.4` | `.github/workflows/ci.yml:88-120` |
| Playground smoke test | `cargo test -p playground` | `.github/workflows/ci.yml:122-135` |
| MSRV (1.99) | `cargo check --all-targets`, with and without `postgres` | `.github/workflows/ci.yml:137-153` |
| Package | `cargo package --list` | `.github/workflows/ci.yml:155-164` |

Local equivalents in `justfile`: `just test`, `just lint`, `just docs`, `just ci`, and
`just ci-full` (`justfile:3-47`).

## Deprecations

None at `0.1.1`. No public item carries a `#[deprecated]` attribute in the source, and the
changelog records no removal. The repository has no tags, so no release-to-release diff can be
computed from tags.

## Migrations

The migration file
`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs` has not changed
since commit `1172797`, which precedes the `0.1.0` changelog entry. The schema therefore did not
change between `0.1.0` and `0.1.1`.

### 0.1.0 to 0.1.1

1. Bump the dependency to `markisaungu-laravel = "0.1"` and refresh `Cargo.lock`.
2. Register `SalakbaliServiceProvider` before `MarkisaunguServiceProvider` if you had not
   already; `enroll` now looks contacts up through `Contacts::find_by_id`
   (`src/services/loyalty/mod.rs:32-44`).
3. No schema change and no data migration are needed.
4. If you evaluate tiers after positive adjustments, read
   [Errors](errors.md#drift-in-tier-recalculation) first. `evaluate_tier` changed to count only
   `Earn` entries, while `earn` still counts every positive delta.

Source: `git log` for the migration file, `git diff 535ab5b^ HEAD` for the source changes.

## Changelog drift

The changelog's newest entry is `0.1.0` dated 2026-12-12 (`CHANGELOG.md:7-17`). The crate is
`0.1.1`, and the release commit `b93e42c` changes only `Cargo.toml`. The `0.1.1` line includes
`535ab5b` (`adjust`, `deactivate_member`, `set_tier_active`, and the `kind == Earn` filter in
`evaluate_tier`) and `fd65f16` (`Contacts::find_by_id`), none of which appear in the changelog.

Practical effect: install `0.1.1` for those methods; do not infer their presence from the
changelog. Recorded as D-002 in the skill's [evidence](../.opencode/skills/markisaungu-laravel/references/evidence.md).

## Upgrade checklist

1. Read `CHANGELOG.md` plus the drift note above; the changelog lags the crate.
2. Keep `laravel-rust` at `0.3.0` in the application unless the whole workspace moves together.
3. Run `just lint` and `just test` in the package, or the CI commands directly.
4. If the application talks to PostgreSQL or MySQL, set `TEST_DATABASE_URL` and run the suite on
   that driver before deploying.
5. Re-check any code that matches on `MarkisaError`; the enum has no `PartialEq` and no
   `Serialize` at `0.1.1`.

## Sources

- `Cargo.toml:1-67`, `Cargo.lock` entries named above
- `CHANGELOG.md:1-17`, `justfile:1-76`, `.github/workflows/ci.yml:1-164`
- `src/services/loyalty/mod.rs:32-44`, `tests/common/mod.rs:6-34`
- `database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:1-52`
- Probe P-003 (fmt and clippy) in the skill's [evidence](../.opencode/skills/markisaungu-laravel/references/evidence.md)
