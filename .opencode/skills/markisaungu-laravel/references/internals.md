# Internals

Scope: the behavior model needed to predict public outcomes in `markisaungu-laravel` `0.1.1`.
Version: `0.1.1` (`79a2c18`). Mirrors: [docs/architecture.md](../../../../docs/architecture.md).

## The model

The package is an append-only point ledger with a cache. `markisaungu_point_entries` is the
source of truth for balances; `markisaungu_members.points_balance` is a cache the writers
maintain. `markisaungu_members.tier_id` is the tier the service last assigned, not a value
derived at read time. `markisaungu_tiers` is configuration.

`Loyalty` is a zero-sized `Copy` service; all methods take `&self`
(`src/services/loyalty/mod.rs:21-30`).

## Tables and ownership

| Table | Owned row | Writes |
| --- | --- | --- |
| `markisaungu_tiers` | A level | `create_tier`, `set_tier_active` |
| `markisaungu_members` | A membership | `enroll`, `deactivate_member`, cache updates in every writer |
| `markisaungu_point_entries` | One balance change | `earn`, `redeem`, `adjust`, `expire` |

Schema: `database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:4-52`.
`tier_id` has no foreign key; `member_id` is a cascade foreign key.

## Lifecycle

### Membership

| State | Entered by | Exits |
| --- | --- | --- |
| Active | `enroll` writes `active = true` | `deactivate_member` |
| Inactive | `deactivate_member` writes `active = false` | No service method; a model update can set it back |

Every balance writer (`earn`, `redeem`, `adjust`) and `evaluate_tier` refuses an inactive member
through `lock_member` (`src/services/loyalty/mod.rs:64-77`). `balance` refuses one through
`active_member` (`src/services/loyalty/mod.rs:54-62`). Lookups do not check the flag
(`src/services/loyalty/find.rs:7-51`).

### Entry

An entry is written and never updated. Its kind fixes the sign and the optional fields:

| Kind | Sign | `expires_at` | `order_key` | Idempotency |
| --- | --- | --- | --- | --- |
| `Earn` | Positive | Optional | Optional | Optional key |
| `Redeem` | Negative | Never | Optional | Optional key |
| `Adjust` | Signed | Never | Never | Optional key |
| `Expire` | Negative | Never | Never | Reference `expire:entry:{id}` |

Sources: `src/services/loyalty/earn.rs:44-55`, `src/services/loyalty/redeem.rs:66-77`, `src/services/loyalty/adjust.rs:66-77`,
`src/services/loyalty/expire.rs:66-77`.

### Tier assignment

`enroll` assigns the highest active tier with `threshold_points <= 0`
(`src/services/loyalty/enroll.rs:29-36`). `earn` and `evaluate_tier` assign the highest active
tier at or below the lifetime total. A deactivated tier is skipped
(`src/services/loyalty/evaluate_tier.rs:28-34`, `src/services/loyalty/set_tier_active.rs:9-23`).
`evaluate_tier` returns `NoTier` and writes nothing when no tier qualifies.

## Transaction boundaries

| Operation | Boundary | Notes |
| --- | --- | --- |
| `enroll` | Insert only (`src/services/loyalty/enroll.rs:39-53`) | Code check, contact lookup, duplicate checks, and tier lookup run before the transaction |
| `earn` | Whole operation (`src/services/loyalty/earn.rs:32-90`) | Key replay check, member lock, entry insert, cache update, tier update |
| `redeem` | Whole operation (`src/services/loyalty/redeem.rs:32-88`) | Key replay check, member lock, balance check, entry insert, cache update |
| `adjust` | Whole operation (`src/services/loyalty/adjust.rs:32-86`) | Key replay check, member lock, non-negative check, entry insert, cache update |
| `evaluate_tier` | Whole operation (`src/services/loyalty/evaluate_tier.rs:12-42`) | Member lock, sum, tier update |
| `expire` | One per earn entry (`src/services/loyalty/expire.rs:30-90`) | Partial progress survives a later failure |
| `create_tier` | None (`src/services/loyalty/tiers.rs:12-32`) | Pre-check then insert |
| `deactivate_member` | None (`src/services/loyalty/deactivate_member.rs:14-24`) | Load then update |
| `set_tier_active` | None (`src/services/loyalty/set_tier_active.rs:13-23`) | Load then update |

`unpack` converts a non-`MarkisaError` that crossed the transaction boundary into
`MarkisaError::Database`, and preserves a typed `MarkisaError` by downcasting
(`src/error.rs:70-77`).

## Concurrency

- `lock_member` is `SELECT ... FOR UPDATE` plus an active check
  (`src/services/loyalty/mod.rs:64-77`). Different-key writers for one member serialize.
- The idempotency check runs before the lock, inside the transaction. Same-key writers can both
  pass it; the unique index on `idempotency_key` decides, and the loser sees `Database`
  (`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:45`).
- `enroll` and `create_tier` have no lock around their duplicate checks. The unique indexes on
  `contact_id`, `code`, and `name` are the final guard.
- Readers take no lock. `balance` can see a snapshot that excludes an in-flight writer, but
  never a partially written entry, because each writer commits atomically.
- `expire` takes a member lock per entry but no lock over the reference check. Concurrent runs
  can both process one entry because `reference` is not unique
  (`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:42`).

## Caching

`points_balance` is written by `enroll` (`0`), `earn`, `redeem`, `adjust`, and `expire`. Each
writer recomputes the sum from the entries inside its transaction and stores it. No read path
invalidates the cache, and no other process updates it. `balance` ignores the cache and sums the
entries (`src/services/loyalty/balance.rs:8-23`); `find_member` returns the cache
(`src/models/member.rs:15-17`). A direct model edit can therefore make the cache and `balance`
disagree without any error.

## Tier drift, step by step

At `0.1.1` the two tier paths use different filters:

1. `earn` loops over all entries and adds `e.delta` when `e.delta > 0`, without checking
   `kind` (`src/services/loyalty/earn.rs:65-71`).
2. `evaluate_tier` adds `e.delta` only when `kind == PointKind::Earn && e.delta > 0`
   (`src/services/loyalty/evaluate_tier.rs:22-26`).
3. A positive `Adjust` entry is in the first total but not the second.
4. `earn` can therefore assign a tier that `evaluate_tier` later rejects with `NoTier`, or rank
   lower.

The source diff that introduced the split is commit `535ab5b`, which added `kind == Earn` to
`evaluate_tier` but did not change the `earn` loop. The drift is recorded as D-001.

## Events

`MemberEnrolled` dispatches after the enrollment transaction (`src/services/loyalty/enroll.rs:57-59`).
`MemberExpired` dispatches per expire entry, after that entry's transaction
(`src/services/loyalty/expire.rs:92-95`). A dispatch failure does not roll back the write; for
`expire`, it aborts the loop and leaves later entries for the next run.

## Invariants

| Invariant | Failure when broken |
| --- | --- |
| `points_balance` equals the sum of the member's deltas | Direct model writes can drift it; `balance` still returns the true sum |
| Each delta is nonzero | `earn` and `redeem` are positive-checked, `adjust` rejects `0`, `expire` writes only a positive cap |
| An idempotency key maps to one entry | A duplicate write is rejected by the unique index |
| An earn entry expires at most once | Only the reference check guards it; serialize `expire` |
| A member has one membership per contact and code | Unique indexes |
| `tier_id` is empty or the last assigned tier | `NoTier` does not clear it |
| Inactive members cannot write | `lock_member` rejects them in every writer |

## Dependency direction

The package consumes `salakbali-laravel` for contacts and `dukupalembang-laravel` for
`TaxRate`. It calls their public services and writes only its own tables
(`src/services/loyalty/mod.rs:32-44`, `src/services/loyalty/tiers.rs:1-17`). Its public API
exposes its own `MemberId` and `HasMember`, not dependency types, and wraps framework and
dependency failures in `MarkisaError::Database` (`src/integration.rs:11-43`,
`src/error.rs:59-77`).

## Sources

- `database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:1-52`
- `src/services/loyalty/` (all operation files and `src/services/loyalty/mod.rs:21-77`)
- `src/models/`, `src/support/`, `src/error.rs:1-77`, `src/events.rs:1-17`,
  `src/integration.rs:1-49`
- `tests/loyalty.rs:1-418`, `tests/integration.rs:1-67`
- `git diff 535ab5b^ HEAD -- src/services/loyalty/evaluate_tier.rs`
