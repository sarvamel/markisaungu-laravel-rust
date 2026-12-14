# Installation

This page takes you from an empty dependency list to a migrated loyalty schema and one enrolled
member.

Applies to: `markisaungu-laravel` `0.1.x` on Rust 1.99 or newer, edition 2024.

## Before you start

- A Laravel for Rust application that already builds (`laravel-rust` `0.3.0`).
- A database driver chosen by the application: SQLite, PostgreSQL, or MySQL.
- `salakbali-laravel` `0.1.0` available, because `enroll` reads `salakbali_contacts`
  (`Cargo.toml:46`, `src/services/loyalty/mod.rs:32-44`).
- The `salakbali` migrations already applied in the same database. The loyalty tests register
  the contact provider before the loyalty provider (`tests/common/mod.rs:6-17`).

## Install

```toml
[dependencies]
markisaungu-laravel = "0.1"
laravel-rust = { version = "0.3.0", features = ["database-postgres"] }
```

Replace `database-postgres` with `database-sqlite` or `database-mysql` if needed. The package
does not choose a driver; its `sqlite`, `postgres`, and `mysql` features only let the crate
build on its own for `cargo publish` and docs.rs (`Cargo.toml:49-54`).

The manifest accepts `salakbali-laravel = "0.1.0"` and `dukupalembang-laravel = "0.1.0"`
(`Cargo.toml:46-47`). The lockfile pins `0.1.0` for both.

## Register the providers

```rust
use laravel::Application;
use markisaungu_laravel::MarkisaunguServiceProvider;
use salakbali_laravel::SalakbaliServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SalakbaliServiceProvider);
        providers.add(MarkisaunguServiceProvider);
    })
    .create();
```

`MarkisaunguServiceProvider::register` adds the package migration directory and calls
`discover` (`src/provider.rs:9-15`). Contact lookup fails at runtime without the salakbali
provider.

## Migrate

```sh
laravel migrate
```

The package migration creates the three tables and the indexes it needs
(`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:4-52`):

- `markisaungu_tiers` with a unique `name`.
- `markisaungu_members` with a unique `contact_id`, a unique `code`, and an index on `tier_id`.
- `markisaungu_point_entries` with a cascade foreign key to members, an index on `member_id`, an
  index on `(kind, expires_at)`, and a unique `idempotency_key`.

## First call

```rust
use markisaungu_laravel::{Loyalty, NewTier};

async fn first_member(contact_id: i64) -> markisaungu_laravel::MarkisaResult<()> {
    let loyalty = Loyalty::new();

    loyalty.create_tier(NewTier::new("bronze", 0)).await?;
    let member = loyalty.enroll(contact_id, "MBR-001").await?;

    assert_eq!(loyalty.balance(member.id).await?, 0);

    Ok(())
}
```

Expected result: one row in `markisaungu_members` with `points_balance = 0` and
`tier_id` pointing at the bronze tier, because enrollment assigns the highest active tier with
`threshold_points <= 0` (`src/services/loyalty/enroll.rs:29-36`).

## Verify

```sh
cargo test -p markisaungu-laravel --all-targets --features sqlite
```

Observed on 2026-12-14 at commit `79a2c18`: 20 tests pass (18 loyalty, 2 integration), exit 0.
The test harness uses SQLite in memory unless `TEST_DATABASE_URL` is set
(`tests/common/mod.rs:6-34`).

## If it fails

| Symptom | Cause | Fix |
| --- | --- | --- |
| `Database` error naming `salakbali_contacts` | `SalakbaliServiceProvider` is not registered or its migrations did not run | Register the contact provider first and migrate |
| `ContactNotFound` | The contact ID does not exist | Create the contact through `Contacts` first |
| `NotCustomer` | The contact kind is `Supplier` or `Staff` | Enroll only `ContactKind::Customer` contacts |
| `InvalidValue` with the code | The code is empty, longer than 64 bytes, or contains whitespace | Trim it, shorten it, or remove whitespace |
| `DuplicateContact` or `DuplicateKey` | The contact or code already has a membership | Look the member up with `find_member_by_contact` or `find_member_by_code` |
| Table not found | The application did not run migrations after registering the provider | Run `laravel migrate` |

## Next

- [Usage](usage.md) for earning, redeeming, tiers, expiry, adjustments, and deactivation.
- [Architecture](architecture.md) for transactions, locks, and the entry model.

## Sources

- `Cargo.toml:41-54`
- `src/provider.rs:9-15`
- `src/services/loyalty/enroll.rs:13-61`, `src/services/loyalty/mod.rs:32-44`
- `database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:4-52`
- `tests/common/mod.rs:6-34`
- Probe P-001 in the skill's [evidence](../.opencode/skills/markisaungu-laravel/references/evidence.md)
