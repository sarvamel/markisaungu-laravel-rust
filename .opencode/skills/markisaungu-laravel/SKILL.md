---
name: markisaungu-laravel
description: Use when adding loyalty memberships to a Laravel for Rust application with markisaungu-laravel 0.1.1: enroll customer contacts, earn and redeem points, evaluate tiers from lifetime earn, expire due points, adjust a balance, or deactivate a member or tier.
---

# markisaungu-laravel usage

Package `markisaungu-laravel` `0.1.1` (commit `79a2c18`, no tag), Rust `1.99`, analyzed
`2026-12-14`.

## 1. Scope

Use this skill when a Laravel for Rust `0.3.0` application must store loyalty memberships,
tiers, and a point ledger, and the customers already exist in `salakbali-laravel`. The package
supplies `Member`, `Tier`, `PointEntry`, `PointKind`, `Loyalty`, `NewTier`, `EarnPoints`,
`RedeemPoints`, `AdjustPoints`, `MemberEnrolled`, `MemberExpired`, `MemberId`, `HasMember`,
`member_column`, `MEMBER_TABLE`, `MEMBER_COLUMN`, and `MarkisaError`.

Do not use it for money, credit, gift cards, stock, orders, or automatic scheduling. It stores
integer points; a caller owns orders and the expiry worker.

## 2. Fast path

1. Install `markisaungu-laravel = "0.1"` and keep `laravel-rust = "0.3.0"` in the application.
2. Register `SalakbaliServiceProvider`, then `MarkisaunguServiceProvider`
   (`tests/common/mod.rs:6-17`).
3. Create a tier with `NewTier::new(name, threshold)` and enroll a customer contact with
   `Loyalty::new().enroll(contact_id, code)` (`src/services/loyalty/enroll.rs:13`).
4. Award points with `earn(EarnPoints::new(member_id, points, reason).idempotency_key(key))`
   (`src/services/loyalty/earn.rs:15`).
5. Verify with `balance(member_id)` (`src/services/loyalty/balance.rs:8`).

```rust,no_run
use markisaungu_laravel::{EarnPoints, Loyalty, NewTier};

async fn first_member(contact_id: i64) -> markisaungu_laravel::MarkisaResult<()> {
    let loyalty = Loyalty::new();

    loyalty.create_tier(NewTier::new("bronze", 0)).await?;
    let member = loyalty.enroll(contact_id, "MBR-001").await?;

    loyalty
        .earn(EarnPoints::new(member.id, 120, "purchase").idempotency_key("earn:7:1"))
        .await?;

    assert_eq!(loyalty.balance(member.id).await?, 120);

    Ok(())
}
```

## 3. Non-negotiable rules

- Only a `ContactKind::Customer` contact can enroll; a missing contact is `ContactNotFound` and a
  supplier or staff contact is `NotCustomer` (`src/services/loyalty/mod.rs:32-44`).
- One membership per contact and one membership per code; the unique indexes are on `contact_id`
  and `code` (`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:20-21`).
- Codes are trimmed, 1 to 64 bytes, no whitespace; hints are `InvalidValue`
  (`src/support/normalize_code.rs:3-15`).
- Idempotency keys are trimmed, 1 to 191 bytes, no whitespace, and **global across the table**
  (`src/support/normalize_idempotency.rs:3-19`,
  `database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:45`).
- `points_balance` is a cache; `balance` sums all entry deltas
  (`src/services/loyalty/balance.rs:8-23`).
- Tiers come from lifetime earned points, not the current balance
  (`src/services/loyalty/evaluate_tier.rs:20-26`).
- `earn` recomputes the tier with every positive delta, including positive `Adjust` entries;
  `evaluate_tier` counts only `Earn` entries (`src/services/loyalty/earn.rs:65-80`,
  `src/services/loyalty/evaluate_tier.rs:20-26`).
- Enrollment assigns the highest active tier with `threshold_points <= 0`
  (`src/services/loyalty/enroll.rs:29-36`).
- `expire` writes one entry per due earn entry, capped by the balance, and marks it with
  `reference = expire:entry:{id}` (`src/services/loyalty/expire.rs:28-77`).
- Keep `laravel-rust` at `0.3.0`; the manifest requires it (`Cargo.toml:42`).

## 4. Footguns

- **Global idempotency key:** reusing a key returns the first entry, even for another member or
  operation, because the lookup filters by key only (`src/services/loyalty/earn.rs:33-40`).
- **Same-key race:** two concurrent calls can both miss the lookup; the loser gets `Database`
  from the unique index, not a replay (`src/error.rs:70-77`).
- **Enrollment race:** duplicate checks are unlocked; the loser gets `Database`, not
  `DuplicateContact` (`src/services/loyalty/enroll.rs:17-27`).
- **Tier drift:** a positive adjustment can promote during `earn`, then `evaluate_tier` can return
  `NoTier` or a lower tier (`src/services/loyalty/earn.rs:57-86`).
- **Expiry cap is final:** a partially covered earn entry is marked expired; the remainder is
  never expired later (`src/services/loyalty/expire.rs:60-77`).
- **Concurrent expiry:** the reference check has no unique index; serialize `expire`
  (`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:42`).
- **`balance` rejects inactive members** with `MemberInactive`; use `find_member` to read the
  cached row (`src/services/loyalty/balance.rs:9`).
- **`NoTier` leaves `tier_id` unchanged:** it is not a demotion (`src/services/loyalty/evaluate_tier.rs:28-34`).
- **`earn_bps` is inert:** it is validated and stored, but no method reads it
  (`src/models/tier.rs:13-15`).
- **Tier ties are nondeterministic:** only `threshold_points desc` is ordered
  (`src/services/loyalty/evaluate_tier.rs:28-33`).
- **Event failure after commit:** a dispatch error does not roll back the write
  (`src/services/loyalty/enroll.rs:57-59`, `src/services/loyalty/expire.rs:92-95`).

## 5. Reference map

| Need | Read |
| --- | --- |
| Signatures, returns, failures | [references/api.md](references/api.md) |
| Task recipes | [references/recipes.md](references/recipes.md) |
| Errors and integration pitfalls | [references/errors-and-pitfalls.md](references/errors-and-pitfalls.md) |
| Schema, lifecycle, concurrency | [references/internals.md](references/internals.md) |
| Versions, drivers, changelog drift | [references/compatibility.md](references/compatibility.md) |
| Coverage, drift, probes | [references/evidence.md](references/evidence.md) |
| Canonical docs | [../../../docs/introduction.md](../../../docs/introduction.md), [../../../docs/usage.md](../../../docs/usage.md) |

## 6. Verification

Run from the package root:

```sh
cargo test -p markisaungu-laravel --all-targets --features sqlite
cargo test -p markisaungu-laravel --doc --features sqlite
```

Expected at `0.1.1`: 18 loyalty tests, 2 integration tests, and 1 doctest pass. For an
application integration, assert a known behavior rather than a count: earning 100 with
`order:1:earn` twice leaves one entry and a balance of 100 (`tests/loyalty.rs:150`).
