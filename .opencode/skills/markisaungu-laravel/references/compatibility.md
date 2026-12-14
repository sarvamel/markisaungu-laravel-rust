# Compatibility

Scope: versions, peers, drivers, and upgrade notes for `markisaungu-laravel` `0.1.1`.
Version: `0.1.1` (`79a2c18`). Mirrors: [docs/compatibility.md](../../../../docs/compatibility.md).

## Identity

| Field | Value | Source |
| --- | --- | --- |
| Crate | `markisaungu-laravel` `0.1.1` | `Cargo.toml:1-3` |
| Library | `markisaungu_laravel` | `Cargo.toml:22-23` |
| Runtime | Rust 1.99 or newer, edition 2024 | `Cargo.toml:4-5` |
| Commit | `79a2c18` | `git log -1` |
| Tag | None; the repository has no tags | `git tag` |
| License | MIT | `Cargo.toml:7` |

## Peer dependencies

| Dependency | Manifest range | Resolved | Required |
| --- | --- | --- | --- |
| `laravel-rust` | `0.3.0` | `0.3.0` (`Cargo.lock:1694-1697`) | Yes |
| `salakbali-laravel` | `0.1.0` | `0.1.0` (`Cargo.lock:3127-3130`) | Yes, for contacts |
| `dukupalembang-laravel` | `0.1.0` | `0.1.0` (`Cargo.lock:807-810`) | Yes, for `TaxRate` |
| `serde` | `1` | Not recorded here | Build |
| `serde_json` | `1` | Not recorded here | Build |
| `thiserror` | `2` | Not recorded here | Build |

Source: `Cargo.toml:41-47`. All three path-relevant versions use caret ranges; the lockfile pins
the analyzed versions.

## Driver features

| Feature | Enables | Use |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | Build and test on its own |
| `postgres` | `laravel-rust/database-postgres` | Build and test on its own |
| `mysql` | `laravel-rust/database-mysql` | Build and test on its own |

The application selects the driver. The package features exist for `cargo publish` and docs.rs
(`Cargo.toml:49-57`). The test harness reads `TEST_DATABASE_URL` to pick the driver
(`tests/common/mod.rs:15-28`).

## CI evidence

| Job | Command focus | Source |
| --- | --- | --- |
| Test (SQLite) | fmt, clippy, tests, doctests, all-features check, rustdoc, publish dry run | `.github/workflows/ci.yml:20-53` |
| Test (PostgreSQL) | `--features postgres` against `postgres:18-alpine` | `.github/workflows/ci.yml:55-86` |
| Test (MySQL) | `--features mysql` against `mysql:8.4` | `.github/workflows/ci.yml:88-120` |
| Playground | `cargo test -p playground` | `.github/workflows/ci.yml:122-135` |
| MSRV (1.99) | `cargo check` with Rust `1.99.0` | `.github/workflows/ci.yml:137-153` |
| Package | `cargo package --list` | `.github/workflows/ci.yml:155-164` |

Local: `just lint`, `just test`, `just docs`, `just ci`, `just ci-full` (`justfile:3-47`).

## Changelog drift

`CHANGELOG.md` ends at `0.1.0` (2026-12-12). The crate is `0.1.1`. The release commit `b93e42c`
changes only `Cargo.toml`; the `0.1.1` line includes `535ab5b` (adjust, deactivate, tier
activation, `kind == Earn` filter) and `fd65f16` (typed contact lookup). None of those changes
appear in the changelog.

Guidance: rely on the source and this skill at `0.1.1`, not on the changelog, for the presence of
`adjust`, `deactivate_member`, and `set_tier_active`. Recorded as D-002.

## 0.1.0 to 0.1.1

1. Update the dependency to `0.1` and refresh the lockfile.
2. Register `SalakbaliServiceProvider` before `MarkisaunguServiceProvider`; enrollment now uses
   `Contacts::find_by_id` (`src/services/loyalty/mod.rs:32-44`).
3. No schema change: the migration file is unchanged since commit `1172797`, before the `0.1.0`
   changelog entry.
4. Behavior change: `evaluate_tier` now requires `kind == Earn`, while `earn` still counts every
   positive delta. Read D-001 before relying on tier results after a positive adjustment.

## Deprecations

None at `0.1.1`. The source has no `#[deprecated]` item, and no tag exists to diff releases.

## Upgrade checks

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p markisaungu-laravel --all-targets --features sqlite
cargo test -p markisaungu-laravel --doc --features sqlite
```

Observed at `79a2c18` on 2026-12-14: all four exit 0; 18 loyalty tests, 2 integration tests, and
1 doctest pass. PostgreSQL and MySQL were not run locally; CI covers them.

## Sources

- `Cargo.toml:1-67`, `Cargo.lock` named entries
- `CHANGELOG.md:1-17`, `justfile:1-76`, `.github/workflows/ci.yml:1-164`
- `src/services/loyalty/mod.rs:32-44`, `tests/common/mod.rs:6-34`
- `git show --stat b93e42c`, `git diff 535ab5b^ HEAD`
- Probe P-003 in [evidence.md](evidence.md)
