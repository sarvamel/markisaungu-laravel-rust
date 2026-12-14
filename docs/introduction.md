# Introduction

`markisaungu-laravel` adds a loyalty program to a Laravel for Rust application: it enrolls
customer contacts, records every point change, assigns tiers from lifetime earned points, and
expires points on a schedule. It stores the data in three tables and exposes one service,
`Loyalty`, plus a typed integration surface for consumer models.

Package `markisaungu-laravel` `0.1.1` (commit `79a2c18`, no tag), Rust 1.99, analyzed
2026-12-14.

## Who this is for

You run a Laravel for Rust application that already stores customer contacts in
`salakbali-laravel` and needs memberships, tiers, and a point balance. You start from a working
database connection and at least one customer contact. You do not need an order package: the
loyalty package never reads orders.

## When not to use it

- You need monetary credit, gift cards, or stored value. Points here are integers, not money.
- You need stock, purchasing, or recipe handling. Those live in other packages.
- You need a loyalty program without contacts. Enrollment requires a `salakbali-laravel`
  contact of kind `Customer`.
- You need automatic point expiry without a scheduler. The package exposes `expire(at)`; a
  worker or command must call it.

## What it stores

| Table | Row | Created by |
| --- | --- | --- |
| `markisaungu_tiers` | A membership level with a threshold, earn rate, JSON benefits, and active flag | `create_tier` |
| `markisaungu_members` | One membership for one customer contact, with a cached balance and tier | `enroll` |
| `markisaungu_point_entries` | One signed balance change of kind `earn`, `redeem`, `expire`, or `adjust` | `earn`, `redeem`, `expire`, `adjust` |

`markisaungu_members.points_balance` is a cache. `Loyalty::balance` recomputes the balance
from every entry, so a drifted cache does not change the returned balance
(`src/services/loyalty/balance.rs:8-23`).

## How the pieces fit

`Loyalty` is a zero-sized service. Every method takes `&self`, so `Loyalty::new()` can be
copied and reused (`src/services/loyalty/mod.rs:21-30`). The multi-step writes (`earn`,
`redeem`, `adjust`, `evaluate_tier`, `expire`) run inside framework transactions; `enroll`
wraps its insert in a transaction and dispatches `MemberEnrolled` after the commit
(`src/services/loyalty/enroll.rs:39-61`).

The package depends on two siblings:

- `salakbali-laravel` loads the contact and checks its kind. A missing contact returns
  `ContactNotFound`; a supplier or staff contact returns `NotCustomer`
  (`src/services/loyalty/mod.rs:32-44`).
- `dukupalembang-laravel` validates `earn_bps` through `TaxRate`, which accepts `0..=10000`
  basis points (`src/services/loyalty/tiers.rs:15-17`).

The package does not depend on an order, payment, or stock package. A caller may store
`order_key` on an entry for its own correlation; the package only writes it
(`src/models/point_entry.rs:47-49`).

## Boundaries

- Points, thresholds, and balances are `i64`. Overflow returns `Overflow`, not a wrapped
  number (`src/error.rs:19-21`).
- The package owns its tables and never writes to `salakbali_contacts` or any other table.
- Tier rows are referenced by plain `tier_id` with no cross-package foreign key; a missing tier
  only matters when evaluation runs (`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:22`).
- No reactivation method exists. `deactivate_member` only flips the flag
  (`src/services/loyalty/deactivate_member.rs:14-24`).

## First success

1. Install `markisaungu-laravel = "0.1"` and register `SalakbaliServiceProvider` then
   `MarkisaunguServiceProvider`.
2. Run the application migrations.
3. Enroll a customer contact with `Loyalty::new().enroll(contact_id, "MBR-001")`.
4. Verify with `Loyalty::new().balance(member.id)`, which returns `0`.

See [Installation](installation.md) and [Usage](usage.md) for the full path.

## Related

- [Installation](installation.md)
- [Usage](usage.md)
- [Architecture](architecture.md)
- [Errors](errors.md)
- [Compatibility](compatibility.md)

## Sources

- `Cargo.toml:1-67`
- `src/lib.rs:1-33`
- `src/models/member.rs:4-27`, `src/models/tier.rs:4-25`, `src/models/point_entry.rs:6-56`
- `src/services/loyalty/enroll.rs:13-61`, `src/services/loyalty/balance.rs:8-23`,
  `src/services/loyalty/mod.rs:21-77`
- `src/services/loyalty/tiers.rs:12-32`, `src/error.rs:4-77`
- `database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:4-52`
- `tests/common/mod.rs:6-34`
