# Usage

This page covers the tasks `Loyalty` supports: enrollment, earning, redemption, adjustments,
tiers, expiry, deactivation, lookups, and the consumer integration surface. Every example uses
the public API at `markisaungu-laravel` `0.1.1`.

## Before you start

- Complete [Installation](installation.md): the package is registered and migrated.
- The `salakbali-laravel` contact provider is registered, and at least one contact of kind
  `ContactKind::Customer` exists.
- `Loyalty` is zero-sized and can be created per call: `let loyalty = Loyalty::new();`
  (`src/services/loyalty/mod.rs:21-30`).

## Enroll a customer

```rust,no_run
use markisaungu_laravel::{Loyalty, NewTier};

async fn enroll(contact_id: i64) -> markisaungu_laravel::MarkisaResult<i64> {
    let loyalty = Loyalty::new();

    loyalty.create_tier(NewTier::new("bronze", 0)).await?;

    let member = loyalty.enroll(contact_id, "MBR-001").await?;

    Ok(member.id)
}
```

1. `enroll` trims and validates the code (1 to 64 bytes, no whitespace)
   (`src/support/normalize_code.rs:3-15`).
2. It loads the contact and rejects a missing contact with `ContactNotFound` and a non-customer
   with `NotCustomer` (`src/services/loyalty/mod.rs:32-44`).
3. It rejects an existing membership for the contact with `DuplicateContact` and an existing
   code with `DuplicateKey` (`src/services/loyalty/enroll.rs:17-27`).
4. It assigns the highest active tier whose `threshold_points <= 0`, if one exists
   (`src/services/loyalty/enroll.rs:29-36`).
5. It inserts the member inside a transaction and dispatches `MemberEnrolled` after the commit
   (`src/services/loyalty/enroll.rs:39-61`).

Enrollment does not emit points and does not require a tier.

## Earn points

```rust,no_run
use markisaungu_laravel::{EarnPoints, Loyalty};

async fn earn(member_id: i64) -> markisaungu_laravel::MarkisaResult<i64> {
    let loyalty = Loyalty::new();

    let entry = loyalty
        .earn(
            EarnPoints::new(member_id, 120, "purchase")
                .reference("receipt-88")
                .order_key("order:1001")
                .idempotency_key("earn:member:7:order:1001"),
        )
        .await?;

    Ok(entry.id)
}
```

`EarnPoints::new(member_id, points, reason)` starts with no reference, order key, expiry, or
idempotency key (`src/support/types/earn_points.rs:22-34`). The builder adds them
(`src/support/types/earn_points.rs:36-58`).

Behavior at `0.1.1`:

- The amount must be positive (`src/support/positive.rs:3-9`).
- The reason is trimmed to 1 to 255 bytes; inner whitespace stays
  (`src/support/normalize_text.rs:3-15`).
- Reference and order key are trimmed to at most 255 bytes and become `None` when empty
  (`src/support/normalize_optional.rs:3-22`).
- The idempotency key is trimmed to at most 191 bytes with no whitespace
  (`src/support/normalize_idempotency.rs:3-19`).
- A replay with the same key returns the existing entry and writes nothing
  (`src/services/loyalty/earn.rs:33-40`).
- The write locks the member row, recomputes the balance from all entries, inserts the entry,
  updates the cached balance, and recalculates the tier in the same transaction
  (`src/services/loyalty/earn.rs:42-90`).
- The tier calculation counts every positive `delta`, including positive `Adjust` entries
  (`src/services/loyalty/earn.rs:65-80`).

`expires_at` is stored on the entry but nothing expires until `expire` runs
(`src/models/point_entry.rs:50-51`).

## Redeem points

```rust,no_run
use markisaungu_laravel::{Loyalty, RedeemPoints};

async fn redeem(member_id: i64) -> markisaungu_laravel::MarkisaResult<()> {
    let loyalty = Loyalty::new();

    loyalty
        .redeem(
            RedeemPoints::new(member_id, 80, "free drink")
                .order_key("order:1002")
                .idempotency_key("redeem:member:7:order:1002"),
        )
        .await?;

    assert_eq!(loyalty.balance(member_id).await?, 40);

    Ok(())
}
```

`redeem` rejects zero or negative amounts with `InvalidPoints`, and an amount above the computed
balance with `InsufficientPoints { member, balance, requested }`
(`src/services/loyalty/redeem.rs:26`, `src/services/loyalty/redeem.rs:55-62`). It writes a
negative entry of kind `Redeem`, so the balance never becomes negative through this path
(`src/services/loyalty/redeem.rs:64-84`).

A replay with the same idempotency key returns the stored entry before the balance check, even
if the balance has since changed (`src/services/loyalty/redeem.rs:33-40`).

## Adjust a balance

```rust,no_run
use markisaungu_laravel::{AdjustPoints, Loyalty};

async fn adjust(member_id: i64) -> markisaungu_laravel::MarkisaResult<()> {
    let loyalty = Loyalty::new();

    loyalty
        .adjust(AdjustPoints::new(member_id, 25, "goodwill").idempotency_key("adjust:member:7:1"))
        .await?;
    loyalty
        .adjust(AdjustPoints::new(member_id, -5, "correction").idempotency_key("adjust:member:7:2"))
        .await?;

    Ok(())
}
```

`adjust` is the operator path for corrections. A zero delta returns `InvalidPoints`, and a
result below zero returns `InsufficientPoints`; the balance stays non-negative
(`src/services/loyalty/adjust.rs:24-26`, `src/services/loyalty/adjust.rs:55-64`). The entry has
kind `Adjust` and no order key or expiry (`src/services/loyalty/adjust.rs:66-77`).

Adjustments do not update `tier_id`. They do count toward the lifetime total the next time
`earn` recomputes the tier, because that loop counts any positive delta
(`src/services/loyalty/earn.rs:65-80`). `evaluate_tier` does not count them
(`src/services/loyalty/evaluate_tier.rs:20-26`). See
[Errors](errors.md#drift-in-tier-recalculation).

## Create tiers

```rust,no_run
use markisaungu_laravel::{Loyalty, NewTier};
use serde_json::json;

async fn tiers() -> markisaungu_laravel::MarkisaResult<()> {
    let loyalty = Loyalty::new();

    loyalty.create_tier(NewTier::new("silver", 500)).await?;
    loyalty
        .create_tier(
            NewTier::new("gold", 1_000)
                .earn_bps(150)
                .benefits(json!({"free_drink": true})),
        )
        .await?;

    Ok(())
}
```

`NewTier::new` defaults `earn_bps` to `100` and benefits to `{}`
(`src/support/types/new_tier.rs:16-25`). `create_tier` trims the name to 1 to 255 bytes,
rejects a negative threshold with `InvalidPoints`, validates `earn_bps` with
`TaxRate` in `0..=10000` (`InvalidRate`), rejects a duplicate name with `DuplicateKey`, and
writes an active tier (`src/services/loyalty/tiers.rs:12-32`). The duplicate check is not
locked, so a concurrent duplicate insert surfaces as `Database` through the unique index
(`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:8`).

`earn_bps` is stored for future pricing use; no method in `0.1.1` reads it
(`src/models/tier.rs:13-15`).

## Evaluate a tier

```rust,no_run
use markisaungu_laravel::{Loyalty, MarkisaError};

async fn evaluate(member_id: i64) -> Result<i64, MarkisaError> {
    let tier = Loyalty::new().evaluate_tier(member_id).await?;

    Ok(tier.id)
}
```

`evaluate_tier` locks the member, sums positive entries whose kind is `Earn`, selects the active
tier with the highest threshold that the total reaches, writes `tier_id`, and returns the tier
(`src/services/loyalty/evaluate_tier.rs:13-40`). With no qualifying active tier it returns
`NoTier` and leaves any existing `tier_id` untouched (`src/services/loyalty/evaluate_tier.rs:28-34`).

Tiers are based on lifetime earned points, not the current balance: spending points does not
lower a tier (`src/services/loyalty/evaluate_tier.rs:20-26`; the test
`tests/loyalty.rs:187` verifies it). A deactivated tier is ignored
(`src/services/loyalty/set_tier_active.rs:9-23`).

If two active tiers share a threshold, only `threshold_points desc` is ordered and the winner
is not deterministic across databases (`src/services/loyalty/evaluate_tier.rs:28-33`). Use
distinct thresholds.

## Expire points

```rust,no_run
use laravel::time::Timestamp;
use markisaungu_laravel::Loyalty;

async fn expire(loyalty: &Loyalty, at: Timestamp) -> markisaungu_laravel::MarkisaResult<usize> {
    loyalty.expire(at).await
}
```

`expire(at)` selects `earn` entries with `expires_at <= at`, in ID order, across all members
(`src/services/loyalty/expire.rs:17-23`). For each entry, in its own transaction:

1. Skip it if a point entry already has `reference = expire:entry:{id}`
   (`src/services/loyalty/expire.rs:28-37`).
2. Skip it if the member is inactive (`src/services/loyalty/expire.rs:39-43`).
3. Compute the current balance; skip it when the balance is zero or negative
   (`src/services/loyalty/expire.rs:45-58`).
4. Expire `min(earn.delta, balance)` (`src/services/loyalty/expire.rs:60-64`).
5. Insert an `expire` entry with that negative delta and the reference, update the cached
   balance, and dispatch `MemberExpired` (`src/services/loyalty/expire.rs:66-95`).

The return value is the number of entries written. A second run with the same `at` skips the
already expired earn entries (`tests/loyalty.rs:257`).

Two limits to plan for:

- The cap is the balance at expiry time. If the earn entry is worth 100 and the balance is 20,
  the entry expires 20 and is marked done; the remaining 80 are never expired later
  (`src/services/loyalty/expire.rs:60-77`).
- The reference check has no unique index behind it
  (`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:42`). Run
  expiry from one worker or serialize the runs; concurrent runs can both pass the check.

Expiry does not change lifetime earned points, so it does not lower a tier.

## Deactivate a member

```rust,no_run
use markisaungu_laravel::Loyalty;

async fn deactivate(member_id: i64) -> markisaungu_laravel::MarkisaResult<()> {
    Loyalty::new().deactivate_member(member_id).await?;

    Ok(())
}
```

`deactivate_member` loads the member, returns it unchanged when it is already inactive, and
otherwise flips `active` to `false` (`src/services/loyalty/deactivate_member.rs:14-24`). Point
entries and `tier_id` stay. After deactivation, `earn`, `redeem`, `adjust`, `evaluate_tier`, and
`balance` return `MemberInactive` (`src/services/loyalty/mod.rs:54-77`). There is no
reactivation method in `0.1.1`.

## Deactivate a tier

```rust,no_run
use markisaungu_laravel::Loyalty;

async fn retire_tier(tier_id: i64) -> markisaungu_laravel::MarkisaResult<()> {
    Loyalty::new().set_tier_active(tier_id, false).await?;

    Ok(())
}
```

`set_tier_active` returns `TierNotFound` for an unknown ID and otherwise flips `active`
(`src/services/loyalty/set_tier_active.rs:13-23`). A deactivated tier keeps its history and the
members that already reference it, but `evaluate_tier` no longer assigns it; a member whose only
qualifying tier is inactive gets `NoTier` (`tests/loyalty.rs:398`).

## Find members and entries

| Call | Returns | Notes | Source |
| --- | --- | --- | --- |
| `find_member(id)` | `Option<Member>` | Direct ID lookup | `src/services/loyalty/find.rs:8` |
| `find_member_by_code(code)` | `Option<Member>` | Trims the code; no length check | `src/services/loyalty/find.rs:13` |
| `find_member_by_contact(contact_id)` | `Option<Member>` | Direct contact lookup | `src/services/loyalty/find.rs:23` |
| `point_entries(member_id)` | `Vec<PointEntry>` | ID order | `src/services/loyalty/find.rs:31` |
| `find_tier(tier_id)` | `Option<Tier>` | Direct ID lookup | `src/services/loyalty/find.rs:40` |
| `active_tiers()` | `Vec<Tier>` | Highest threshold first | `src/services/loyalty/find.rs:45` |

Lookups are read-only and do not reject an inactive member; only `balance` does
(`src/services/loyalty/balance.rs:9`). `find_member_by_code` trims the input and returns `None`
for an empty string without querying (`src/services/loyalty/find.rs:13-20`).

## Consumer integration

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

async fn member_for(order: &Order) -> markisaungu_laravel::MarkisaResult<Option<Member>> {
    Loyalty::new().member_for(order).await
}
```

`member_column` adds a nullable, indexed `member_id` column and no foreign key
(`src/integration.rs:45-49`). The constants are `MEMBER_TABLE = "markisaungu_members"` and
`MEMBER_COLUMN = "member_id"` (`src/integration.rs:5-9`). `member_for` reads the ID through the
trait and resolves it; `members_by_ids` loads many members in one query ordered by ID
(`src/services/loyalty/integration.rs:13-34`). The package never imports the consumer model.

## One order, end to end

```rust,no_run
use laravel::time::Timestamp;
use markisaungu_laravel::{EarnPoints, Loyalty, NewTier, RedeemPoints};

async fn order_flow(contact_id: i64, expires_at: Timestamp)
    -> markisaungu_laravel::MarkisaResult<()>
{
    let loyalty = Loyalty::new();

    loyalty.create_tier(NewTier::new("bronze", 0)).await?;
    loyalty.create_tier(NewTier::new("gold", 1_000)).await?;

    let member = loyalty.enroll(contact_id, "MBR-100").await?;

    loyalty
        .earn(
            EarnPoints::new(member.id, 700, "order")
                .order_key("order:9001")
                .idempotency_key("earn:member:1:order:9001")
                .expires_at(expires_at),
        )
        .await?;

    loyalty
        .redeem(
            RedeemPoints::new(member.id, 200, "free drink")
                .order_key("order:9001")
                .idempotency_key("redeem:member:1:order:9001"),
        )
        .await?;

    assert_eq!(loyalty.balance(member.id).await?, 500);
    assert_eq!(loyalty.evaluate_tier(member.id).await?.name, "bronze");

    Ok(())
}
```

The test suite covers the same paths: enrollment, duplicate rejection, earn and redeem,
idempotent replays, tier evaluation from lifetime earn, expiry, adjustments, and deactivation
(`tests/loyalty.rs:45-418`).

## Failure modes

| Symptom | Cause | Fix |
| --- | --- | --- |
| `InsufficientPoints` on redeem | The computed balance is below the requested amount | Check `balance` first; do not redeem more than it returns |
| `MemberInactive` on earn, redeem, adjust, balance, or evaluate | The member is deactivated | Reactivate through the model if the operator intends it; no method exists |
| A replay returns another member's entry | The idempotency key is global across the table | Make keys unique per operation and member |
| `Database` on a duplicate write | A concurrent enrollment or tier insert passed the pre-check and hit a unique index | Treat it as a duplicate and read the existing row |
| `NoTier` after an adjustment | The tier was promoted by `earn` counting the adjustment, then `evaluate_tier` excluded it | Use `earn` or `evaluate_tier` consistently; see the drift note |
| Expiry writes fewer entries than expected | Entries are already marked expired, members are inactive, or the balance is zero | Inspect `reference = expire:entry:{id}` and the member state |

## Related

- [Architecture](architecture.md) for the transaction and lock model.
- [Errors](errors.md) for every variant and recovery.
- [Compatibility](compatibility.md) for versions, drivers, and the changelog gap.

## Sources

- `src/services/loyalty/`: all operation files
- `src/support/`: normalizers and input builders
- `src/integration.rs:1-49`, `src/error.rs:1-77`
- `tests/loyalty.rs:1-418`, `tests/integration.rs:1-67`
- Probes P-001 to P-004 in the skill's [evidence](../.opencode/skills/markisaungu-laravel/references/evidence.md)
