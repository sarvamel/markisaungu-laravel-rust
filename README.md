# markisaungu-laravel

`markisaungu-laravel` is a Laravel for Rust package for loyalty memberships. It enrolls
customer contacts from `salakbali-laravel`, records point earnings, redemptions, adjustments,
and expiry in an append-only entry table, evaluates membership tiers from lifetime earned
points, and exposes a consumer integration surface for typed member references.

The crate name is `markisaungu-laravel`; the library name is `markisaungu_laravel`.

## Status

| Field | Value |
| --- | --- |
| Version | `0.1.8` (`Cargo.toml:3`) |
| Runtime | Rust 1.99 or newer, edition 2024 (`Cargo.toml:4-5`) |
| Maintenance | Unknown; the repository states no policy. Latest release is `0.1.8`. |
| License | MIT (`Cargo.toml:7`, `LICENSE.md:1`) |

## What it is

The package owns three tables and one service:

- `Member` is a customer enrolled in the loyalty program, mapped to `markisaungu_members`
  (`src/models/member.rs:4-27`).
- `Tier` is a membership level with a threshold, an earn rate in basis points, JSON benefits,
  and an active flag, mapped to `markisaungu_tiers` (`src/models/tier.rs:4-25`).
- `PointEntry` is one signed balance change, mapped to `markisaungu_point_entries`;
  `PointKind` is `Earn`, `Redeem`, `Expire`, or `Adjust` (`src/models/point_entry.rs:6-30`,
  `src/models/point_entry.rs:32-56`).
- `Loyalty` is a zero-sized service that runs every operation (`src/services/loyalty/`).
- `NewTier`, `EarnPoints`, `RedeemPoints`, and `AdjustPoints` are input builders
  (`src/support/types/`).
- `MemberEnrolled` and `MemberExpired` are events dispatched after the write commits
  (`src/events.rs:5-17`).
- `MarkisaError` is the single error type with 14 variants (`src/error.rs:6-62`).
- `MemberId`, `HasMember`, `member_column`, `MEMBER_TABLE`, and `MEMBER_COLUMN` are the
  consumer integration surface (`src/integration.rs:6-49`).

The package depends on two sibling packages:

- `salakbali-laravel` for the contact lookup. Enrollment only accepts a contact whose kind is
  `ContactKind::Customer` (`Cargo.toml:46`, `src/services/loyalty/mod.rs:32-44`).
- `dukupalembang-laravel` for `TaxRate`, used only to validate `earn_bps` in `0..=10000`
  (`Cargo.toml:47`, `src/services/loyalty/tiers.rs:15-17`).

The package does not know orders, payments, or stock. A caller may attach `order_key` to an
entry, but the package never reads an order. Points are `i64` integers, not money.

## The rules

| Rule | Behavior | Source |
| --- | --- | --- |
| Points are integers | Every amount and balance is `i64`; overflow returns `Overflow` | `src/services/loyalty/earn.rs:65-71`, `src/error.rs:19-21` |
| One membership per customer contact | A second enrollment for the same contact returns `DuplicateContact` | `src/services/loyalty/enroll.rs:17-23` |
| One membership per code | A second enrollment with the same code returns `DuplicateKey` | `src/services/loyalty/enroll.rs:25-27` |
| Only customers enroll | A supplier or staff contact returns `NotCustomer` | `src/services/loyalty/mod.rs:32-44` |
| Member codes are trimmed and short | 1 to 64 bytes after trimming, no whitespace inside; otherwise `InvalidValue` | `src/support/normalize_code.rs:3-15` |
| Idempotency keys are global | Trimmed, 1 to 191 bytes, no whitespace; the unique index spans every member and every point kind | `src/support/normalize_idempotency.rs:3-19`, `database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:45` |
| Reasons are trimmed text | 1 to 255 bytes after trimming; inner whitespace is kept | `src/support/normalize_text.rs:3-15` |
| References and order keys are optional | Trimmed, 1 to 255 bytes; an empty value becomes `None` | `src/support/normalize_optional.rs:3-22` |
| Earned points are positive | `earn` rejects zero and negative amounts with `InvalidPoints` | `src/support/positive.rs:3-9` |
| Redemptions are positive and covered | `redeem` rejects zero or negative amounts and any amount above the computed balance | `src/services/loyalty/redeem.rs:55-62` |
| Adjustments are signed and non-negative | `adjust` rejects `0` and any result below zero; the entry kind is `Adjust` | `src/services/loyalty/adjust.rs:24-26`, `src/services/loyalty/adjust.rs:55-64` |
| Balance is computed from entries | `balance` sums every `delta`; `points_balance` is a cache updated by the writers | `src/services/loyalty/balance.rs:8-23`, `src/models/member.rs:15-17` |
| Tiers use lifetime earned points | `evaluate_tier` counts only positive entries whose kind is `Earn` | `src/services/loyalty/evaluate_tier.rs:20-26` |
| The highest reached active tier wins | Active tiers with `threshold_points` at or below the total are ordered descending and the first is assigned | `src/services/loyalty/evaluate_tier.rs:28-34` |
| Enrollment assigns a free tier | At enrollment only active tiers with `threshold_points <= 0` qualify | `src/services/loyalty/enroll.rs:29-36` |
| Expiry is per earn entry | `expire` writes one `expire` entry per due earn entry, capped by the current balance | `src/services/loyalty/expire.rs:17-23`, `src/services/loyalty/expire.rs:60-64` |
| The same earn entry never expires twice | The written entry carries `reference = expire:entry:{id}` and a later run skips it | `src/services/loyalty/expire.rs:28-37` |
| Inactive members cannot transact | `earn`, `redeem`, `adjust`, `evaluate_tier`, and `balance` return `MemberInactive` | `src/services/loyalty/mod.rs:54-77` |
| Deactivation keeps history | `deactivate_member` only flips `active`; point entries and the tier stay | `src/services/loyalty/deactivate_member.rs:14-24` |
| Tier deactivation keeps history | `set_tier_active` flips `active`; the tier is only removed from evaluation | `src/services/loyalty/set_tier_active.rs:13-23` |
| No order awareness | `order_key` is stored on the entry and never read by the package | `src/models/point_entry.rs:47-49` |

Known drift at `0.1.1`: `earn` recomputes the tier with `if e.delta > 0` without checking
`PointKind`, while `evaluate_tier` requires `kind == Earn`. A positive `Adjust` entry can
therefore promote a member during the next `earn` call, and a later `evaluate_tier` can then
return `NoTier` or a lower tier. See [Errors](docs/errors.md#drift-in-tier-recalculation) and
[references/evidence.md](.opencode/skills/markisaungu-laravel/references/evidence.md) in the skill.

## Install

```toml
[dependencies]
markisaungu-laravel = "0.1"
```

Keep `laravel-rust = "0.3.0"` in the application and choose the database driver there
(`Cargo.toml:42`, `Cargo.toml:51-54`). Register the contact provider before the loyalty
provider, because `enroll` reads `salakbali_contacts`:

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

The test harness registers the same two providers in that order (`tests/common/mod.rs:6-17`).
`register` adds `database/migrations` and calls `discover` (`src/provider.rs:9-15`); the
migration creates the three tables
(`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:4-52`).

## Quick start

```rust,no_run
use markisaungu_laravel::{EarnPoints, Loyalty, NewTier};

async fn first_member(contact_id: i64) -> markisaungu_laravel::MarkisaResult<()> {
    let loyalty = Loyalty::new();

    loyalty.create_tier(NewTier::new("silver", 500)).await?;
    let member = loyalty.enroll(contact_id, "MBR-001").await?;

    loyalty
        .earn(EarnPoints::new(member.id, 120, "purchase").idempotency_key("order:1:earn"))
        .await?;

    assert_eq!(loyalty.balance(member.id).await?, 120);

    Ok(())
}
```

`NewTier::new(name, threshold_points)` sets `earn_bps` to `100` and empty JSON benefits
(`src/support/types/new_tier.rs:16-25`). `enroll` trims the code, checks the contact kind and
the two unique fields, then writes the member inside a transaction; `MemberEnrolled` is
dispatched after the commit (`src/services/loyalty/enroll.rs:13-61`).

## Enroll a member

```rust,no_run
use markisaungu_laravel::{Loyalty, MarkisaError, NewTier};

async fn enroll(contact_id: i64) -> Result<i64, MarkisaError> {
    let loyalty = Loyalty::new();

    // Optional: a free tier is assigned at enrollment.
    loyalty.create_tier(NewTier::new("bronze", 0)).await?;

    let member = loyalty.enroll(contact_id, "MBR-002").await?;

    Ok(member.id)
}
```

Enrollment accepts only `ContactKind::Customer`; the contact is loaded through
`Contacts::find_by_id(ContactId::new(contact_id))` and a missing contact returns
`ContactNotFound` (`src/services/loyalty/mod.rs:32-44`). A failure from the contact store is
mapped to `Database` (`src/services/loyalty/mod.rs:36`).

The duplicate checks run before the insert and are not protected by a lock. Two concurrent
enrollments can pass both checks; the unique index on `contact_id` and `code` then rejects
the second write, and `unpack` reports the framework error as `Database`, not
`DuplicateContact` (`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:20-21`,
`src/error.rs:70-77`).

## Earn and redeem points

```rust,no_run
use markisaungu_laravel::{EarnPoints, Loyalty, RedeemPoints};

async fn order_points(member_id: i64) -> markisaungu_laravel::MarkisaResult<()> {
    let loyalty = Loyalty::new();

    loyalty
        .earn(
            EarnPoints::new(member_id, 120, "purchase")
                .order_key("order:1001")
                .idempotency_key("order:1001:earn"),
        )
        .await?;

    loyalty
        .redeem(
            RedeemPoints::new(member_id, 50, "free drink")
                .order_key("order:1002")
                .idempotency_key("order:1002:redeem"),
        )
        .await?;

    assert_eq!(loyalty.balance(member_id).await?, 70);

    Ok(())
}
```

`earn` and `redeem` open one transaction, check the idempotency key, lock the member row with
`lock_for_update`, recompute the balance from every entry, write the new entry, and update the
cached `points_balance` (`src/services/loyalty/earn.rs:32-90`,
`src/services/loyalty/redeem.rs:32-88`). A replay with the same key returns the stored entry
without a second write (`src/services/loyalty/earn.rs:33-40`).

The idempotency key is global: the lookup filters by key only, and the unique index is on the
whole table (`src/services/loyalty/earn.rs:34-38`,
`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:45`). Reusing a key
for a different member or a different operation returns the first entry, which may belong to
another member. Prefix keys with the operation and the entity, for example
`earn:member:{id}:order:{key}`.

`earn` also recomputes the tier in the same transaction. It counts every entry with a positive
`delta`, including positive adjustments, and assigns the highest active tier reached
(`src/services/loyalty/earn.rs:57-86`). The expiry timestamp is stored on the entry and has no
effect until `expire` runs (`src/models/point_entry.rs:50-51`).

## Add or subtract an adjustment

```rust,no_run
use markisaungu_laravel::{AdjustPoints, Loyalty};

async fn correct(member_id: i64) -> markisaungu_laravel::MarkisaResult<()> {
    let loyalty = Loyalty::new();

    loyalty
        .adjust(AdjustPoints::new(member_id, 30, "goodwill").idempotency_key("adjust:42"))
        .await?;

    assert_eq!(loyalty.balance(member_id).await?, 150);

    Ok(())
}
```

`adjust` writes a signed `Adjust` entry. A zero delta is rejected with `InvalidPoints`, and a
result below zero is rejected with `InsufficientPoints`; the balance is never negative
(`src/services/loyalty/adjust.rs:24-26`, `src/services/loyalty/adjust.rs:55-64`). The
adjustment does not update the tier. Because `earn` counts positive deltas of any kind, a
positive adjustment still enters the lifetime total on the next `earn` call; see the drift
note above.

## Evaluate tiers

```rust,no_run
use markisaungu_laravel::{Loyalty, MarkisaError};

async fn tier_for(member_id: i64) -> Result<i64, MarkisaError> {
    let loyalty = Loyalty::new();

    let tier = loyalty.evaluate_tier(member_id).await?;

    Ok(tier.id)
}
```

`evaluate_tier` locks the member, sums positive `Earn` entries only, picks the active tier with
the highest threshold that the total reaches, writes `tier_id`, and returns the tier
(`src/services/loyalty/evaluate_tier.rs:11-45`). With no qualifying active tier it returns
`NoTier` and leaves `tier_id` unchanged (`src/services/loyalty/evaluate_tier.rs:34`). A tier
deactivated with `set_tier_active` stays in the table but is ignored by evaluation
(`src/services/loyalty/set_tier_active.rs:9-23`).

If two active tiers share a threshold, the query orders only by `threshold_points desc` and
the chosen row is not deterministic across databases (`src/services/loyalty/evaluate_tier.rs:28-33`).
Use distinct thresholds.

## Expire points

```rust,no_run
use laravel::time::Timestamp;

async fn expire_due(loyalty: &markisaungu_laravel::Loyalty, at: Timestamp)
    -> markisaungu_laravel::MarkisaResult<usize>
{
    loyalty.expire(at).await
}
```

`expire` reads every `earn` entry whose `expires_at` is set and at or before `at`, in ID order.
For each entry it opens a transaction, skips the entry when an `expire` entry with
`reference = expire:entry:{id}` already exists, skips inactive members, caps the expired amount
at the remaining balance, writes one `expire` entry, updates the cache, and dispatches
`MemberExpired` (`src/services/loyalty/expire.rs:16-99`).

Two consequences follow from the source:

- The cap means a partially covered earn entry is marked expired by reference. Points above
  the cap are never expired later, even if the balance grows again
  (`src/services/loyalty/expire.rs:60-77`).
- The duplicate check is a plain reference lookup, and `reference` has no unique index
  (`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:42`). Two
  concurrent `expire` runs can both pass the check before either commits. Run expiry from one
  worker, or serialize it.

Expiry never lowers lifetime earned points, so it does not lower a tier.

## Deactivate a member or a tier

```rust,no_run
use markisaungu_laravel::Loyalty;

async fn turn_off(loyalty: &Loyalty, member_id: i64, tier_id: i64)
    -> markisaungu_laravel::MarkisaResult<()>
{
    loyalty.deactivate_member(member_id).await?;
    loyalty.set_tier_active(tier_id, false).await?;

    Ok(())
}
```

`deactivate_member` is idempotent and keeps the point history
(`src/services/loyalty/deactivate_member.rs:14-24`). After deactivation, `earn`, `redeem`,
`adjust`, `evaluate_tier`, and `balance` return `MemberInactive`
(`src/services/loyalty/mod.rs:54-77`). There is no reactivation method; set `active` through
the model if an operator tool needs it.

## Consumer integration

A consumer model stores a nullable `member_id`, implements `HasMember`, and uses the migration
fragment. The package never imports the consumer.

```rust,no_run
use laravel::db::schema::Blueprint;
use markisaungu_laravel::{HasMember, Loyalty, MemberId, member_column};

struct Order {
    member_id: Option<i64>,
}

impl HasMember for Order {
    fn member_id(&self) -> Option<MemberId> {
        self.member_id.map(MemberId::new)
    }
}

fn add_column(table: &mut Blueprint) {
    member_column(table);
}

async fn member_of(order: &Order) -> markisaungu_laravel::MarkisaResult<Option<i64>> {
    Ok(Loyalty::new().member_for(order).await?.map(|member| member.id))
}
```

`member_column` adds a nullable indexed `member_id` and no cross-package foreign key
(`src/integration.rs:45-49`). `member_for` and `members_by_ids` resolve through the service
(`src/services/loyalty/integration.rs:7-34`). `MEMBER_TABLE` is `markisaungu_members` and
`MEMBER_COLUMN` is `member_id` (`src/integration.rs:6-9`).

## API

### Types

| Type | Purpose | Source |
| --- | --- | --- |
| `Member` | Stored membership row | `src/models/member.rs:4-27` |
| `Tier` | Stored tier row | `src/models/tier.rs:4-25` |
| `PointEntry` | Stored balance change | `src/models/point_entry.rs:32-56` |
| `PointKind` | `Earn`, `Redeem`, `Expire`, `Adjust` | `src/models/point_entry.rs:6-30` |
| `NewTier` | Tier input, default `earn_bps = 100` | `src/support/types/new_tier.rs:4-38` |
| `EarnPoints` | Earn input with reference, order key, expiry, idempotency key | `src/support/types/earn_points.rs:4-59` |
| `RedeemPoints` | Redeem input with reference, order key, idempotency key | `src/support/types/redeem_points.rs:3-48` |
| `AdjustPoints` | Signed correction input | `src/support/types/adjust_points.rs:3-39` |
| `MemberId` | Typed member identifier | `src/integration.rs:11-37` |
| `HasMember` | Consumer trait for a member reference | `src/integration.rs:39-43` |
| `MarkisaError` | Error type, 14 variants | `src/error.rs:4-62` |

### Methods

| Method | Returns | Source |
| --- | --- | --- |
| `Loyalty::new` | Zero-sized service | `src/services/loyalty/mod.rs:21-30` |
| `enroll(contact_id, code)` | `Member` | `src/services/loyalty/enroll.rs:13` |
| `earn(EarnPoints)` | `PointEntry` | `src/services/loyalty/earn.rs:15` |
| `redeem(RedeemPoints)` | `PointEntry` | `src/services/loyalty/redeem.rs:16` |
| `adjust(AdjustPoints)` | `PointEntry` | `src/services/loyalty/adjust.rs:15` |
| `expire(at)` | Number of entries written | `src/services/loyalty/expire.rs:16` |
| `evaluate_tier(member_id)` | `Tier` | `src/services/loyalty/evaluate_tier.rs:11` |
| `balance(member_id)` | `i64` | `src/services/loyalty/balance.rs:8` |
| `create_tier(NewTier)` | `Tier` | `src/services/loyalty/tiers.rs:12` |
| `deactivate_member(member_id)` | `Member` | `src/services/loyalty/deactivate_member.rs:14` |
| `set_tier_active(tier_id, active)` | `Tier` | `src/services/loyalty/set_tier_active.rs:13` |
| `find_member`, `find_member_by_code`, `find_member_by_contact` | `Option<Member>` | `src/services/loyalty/find.rs:7-28` |
| `point_entries(member_id)` | `Vec<PointEntry>` in ID order | `src/services/loyalty/find.rs:30-37` |
| `find_tier`, `active_tiers` | `Option<Tier>`, `Vec<Tier>` | `src/services/loyalty/find.rs:39-51` |
| `find_member_by_id`, `member_for`, `members_by_ids` | Typed-ID helpers | `src/services/loyalty/integration.rs:7-34` |

Full signatures and defaults are in [Usage](docs/usage.md) and the skill's [api.md](.opencode/skills/markisaungu-laravel/references/api.md).

## Errors

`MarkisaError` has 14 variants:

| Variant | Trigger | Source |
| --- | --- | --- |
| `InvalidValue` | Empty or too long code, reason, reference, order key, or idempotency key | `src/error.rs:8-12` |
| `InvalidPoints` | Zero or negative amount, negative threshold, zero adjustment | `src/error.rs:13-15` |
| `InvalidRate` | `earn_bps` outside `0..=10000` | `src/error.rs:16-18` |
| `Overflow` | A balance or lifetime total would overflow `i64` | `src/error.rs:19-21` |
| `ContactNotFound` | No contact with the given ID | `src/error.rs:22-24` |
| `NotCustomer` | The contact is a supplier or staff member | `src/error.rs:25-27` |
| `MemberNotFound` | No member with the given ID | `src/error.rs:28-30` |
| `MemberInactive` | The member is deactivated | `src/error.rs:31-33` |
| `TierNotFound` | No tier with the given ID | `src/error.rs:34-36` |
| `NoTier` | No active tier qualifies for the lifetime total | `src/error.rs:37-39` |
| `DuplicateKey` | The member code or tier name already exists | `src/error.rs:40-45` |
| `DuplicateContact` | The contact already has a membership | `src/error.rs:46-48` |
| `InsufficientPoints` | A redemption or adjustment exceeds the balance | `src/error.rs:49-58` |
| `Database` | The framework or a dependency failed | `src/error.rs:59-61` |

Every variant, retry guidance, and the error shape are in [Errors](docs/errors.md).
`MarkisaError` does not implement `PartialEq`; match on the variant instead.

## Test and verify

```sh
cargo test -p markisaungu-laravel --all-targets --features sqlite
cargo test -p markisaungu-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Observed on 2026-12-14 at commit `79a2c18`: 18 `tests/loyalty.rs` tests and 2
`tests/integration.rs` tests pass, one doctest passes, `cargo fmt` and `cargo clippy` exit 0.
The test harness uses SQLite in memory by default and switches to PostgreSQL or MySQL when
`TEST_DATABASE_URL` is set (`tests/common/mod.rs:6-34`). CI runs the same suite on SQLite,
PostgreSQL, and MySQL (`.github/workflows/ci.yml:20-120`).

## Compatibility

| Package | Runtime | Status |
| --- | --- | --- |
| `0.1.x` | Rust 1.99 or newer, edition 2024 | Supported |
| `laravel-rust 0.3.0` | Fixed by the lockfile | Supported |
| `salakbali-laravel 0.1.0` | Required for contact lookup | Supported |
| `dukupalembang-laravel 0.1.0` | Required for `TaxRate` | Supported |

The manifest accepts `0.1.x` for the two siblings; `Cargo.lock` pins `salakbali-laravel 0.1.0`
(`Cargo.lock:3127-3130`), `dukupalembang-laravel 0.1.0` (`Cargo.lock:807-810`), and
`laravel-rust 0.3.0` (`Cargo.lock:1694-1697`). The changelog stops at `0.1.0`, while the crate
is `0.1.1`; see [Compatibility](docs/compatibility.md#changelog-drift) before upgrading.

## Sources

- `Cargo.toml:1-67`
- `src/lib.rs:1-33`
- `src/models/`, `src/services/loyalty/`, `src/support/`, `src/error.rs`, `src/events.rs`,
  `src/integration.rs`, `src/provider.rs`
- `database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:1-52`
- `tests/loyalty.rs:1-418`, `tests/integration.rs:1-67`, `tests/common/mod.rs:1-34`
- `justfile:1-76`, `.github/workflows/ci.yml:1-164`, `CHANGELOG.md:1-17`
- Probes P-001 to P-004 in the skill's [references/evidence.md](.opencode/skills/markisaungu-laravel/references/evidence.md)
