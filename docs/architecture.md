# Architecture

`markisaungu-laravel` is an entry ledger with a cached balance. Every point change is an
immutable row in `markisaungu_point_entries`; `markisaungu_members.points_balance` is a cache the
writers keep in step. Tiers are a separate table, evaluated from lifetime earned entries.

Package `markisaungu-laravel` `0.1.1` (commit `79a2c18`). This page describes the model needed
to predict a public outcome.

## Schema

| Table | Columns | Constraints |
| --- | --- | --- |
| `markisaungu_tiers` | `id`, `name`, `threshold_points`, `earn_bps`, `benefits` (JSON), `active`, timestamps | Unique `name` (`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:6-14`) |
| `markisaungu_members` | `id`, `contact_id`, `code`, `tier_id`, `points_balance`, `joined_at`, `active`, timestamps | Unique `contact_id`, unique `code`, index on `tier_id` (`:17-29`) |
| `markisaungu_point_entries` | `id`, `member_id`, `delta`, `kind`, `reason`, `reference`, `order_key`, `expires_at`, `idempotency_key`, `created_at` | Cascade foreign key to members, index on `member_id`, index on `(kind, expires_at)`, unique `idempotency_key` (`:32-49`) |

`tier_id` has no foreign key, and `member_id` is the only cross-row reference. Deleting a member
through the model cascades its entries; the package exposes no delete method
(`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:35-38`).

## The ledger

An entry is one signed change:

| Kind | Written by | Sign | `order_key` | `expires_at` |
| --- | --- | --- | --- | --- |
| `Earn` | `earn` | Positive | Optional | Optional |
| `Redeem` | `redeem` | Negative | Optional | Never |
| `Expire` | `expire` | Negative | Never | Never |
| `Adjust` | `adjust` | Signed, nonzero | Never | Never |

`balance` sums `delta` over every entry for the member; the cache is never trusted
(`src/services/loyalty/balance.rs:8-23`). `point_entries` returns the same rows in ID order
(`src/services/loyalty/find.rs:31-37`).

The four kinds are the only values `PointKind` accepts, and the stored names are `earn`,
`redeem`, `expire`, and `adjust` (`src/models/point_entry.rs:6-30`).

## Write paths

| Operation | Transaction | Lock | Recomputes |
| --- | --- | --- | --- |
| `enroll` | Insert only; duplicate checks and tier lookup run outside | None | Sets balance `0` |
| `earn` | Whole operation | `lock_member` | Balance and tier |
| `redeem` | Whole operation | `lock_member` | Balance |
| `adjust` | Whole operation | `lock_member` | Balance |
| `evaluate_tier` | Whole operation | `lock_member` | Tier |
| `expire` | One transaction per earn entry | `lock_member` per entry | Balance |
| `create_tier` | No transaction; pre-check then insert | None | None |
| `deactivate_member` | No transaction; one update | None | None |
| `set_tier_active` | No transaction; one update | None | None |
| `balance`, `find*`, `point_entries` | None | None | None |

Sources: `src/services/loyalty/enroll.rs:13-61`, `src/services/loyalty/earn.rs:32-90`, `src/services/loyalty/redeem.rs:32-88`,
`src/services/loyalty/adjust.rs:32-86`, `src/services/loyalty/evaluate_tier.rs:12-42`, `src/services/loyalty/expire.rs:30-90`, `src/services/loyalty/tiers.rs:12-32`,
`src/services/loyalty/deactivate_member.rs:14-24`, `src/services/loyalty/set_tier_active.rs:13-23`, `src/services/loyalty/balance.rs:8-23`,
`src/services/loyalty/find.rs:7-51`.

`lock_member` is a `SELECT ... FOR UPDATE` that also rejects an inactive member
(`src/services/loyalty/mod.rs:64-77`). The writers that do not lock (`enroll`, `create_tier`)
lean on unique indexes for the last line of defense.

## Idempotency

`earn`, `redeem`, and `adjust` accept an `idempotency_key`. The key is trimmed and validated to
1 to 191 bytes with no whitespace; an empty value becomes `None`
(`src/support/normalize_idempotency.rs:3-19`). Before locking the member, each writer runs a
lookup on `idempotency_key` alone and returns the stored entry when found
(`src/services/loyalty/earn.rs:33-40`, `src/services/loyalty/redeem.rs:33-40`, `src/services/loyalty/adjust.rs:33-40`).

Two properties follow:

- The key namespace is global. A key created by an `earn` for member A is returned by a `redeem`
  for member B, because neither the member nor the kind is part of the lookup.
- Two concurrent requests with the same key can both miss the lookup, then race the unique
  index. One commit wins; the other receives the framework unique violation, which `unpack`
  reports as `Database` (`src/error.rs:70-77`). A retry then returns the stored entry.

`expire` does not use `idempotency_key`. It marks each processed earn entry with
`reference = expire:entry:{id}` and checks for that reference first
(`src/services/loyalty/expire.rs:28-37`). The reference column has no unique index, so that
check is advisory under concurrency.

## Tier calculation

Two functions compute tiers with different filters:

| Path | Counts | Writes |
| --- | --- | --- |
| `earn` (after each award) | Every entry with `delta > 0` | `tier_id` |
| `evaluate_tier` | Every entry with `kind == Earn` and `delta > 0` | `tier_id` |

Sources: `src/services/loyalty/earn.rs:57-86`, `src/services/loyalty/evaluate_tier.rs:20-38`.

This is a real drift at `0.1.1`: a positive `Adjust` is counted by `earn` but not by
`evaluate_tier`. A member can be promoted during an `earn`, then `evaluate_tier` can return
`NoTier` or a lower tier. Both paths choose the active tier with the highest
`threshold_points` at or below the total, ordered by `threshold_points desc`; ties are
database-dependent (`src/services/loyalty/evaluate_tier.rs:28-34`).

Enrollment chooses the highest active tier with `threshold_points <= 0`, so a free tier is
assigned at signup (`src/services/loyalty/enroll.rs:29-36`).

## Expiry

`expire(at)` reads all due `earn` entries in ID order, then processes each in its own
transaction (`src/services/loyalty/expire.rs:16-99`). Processing skips an entry that already has
its `expire:entry:{id}` reference, skips inactive members, caps the amount at the current
balance, writes one negative `expire` entry, updates the cache, and dispatches `MemberExpired`
inside the loop.

The per-entry transaction means a failure halfway through leaves earlier entries committed and
reports an error. A rerun continues: processed entries carry their reference and are skipped.
Because the cap is applied once, an earn entry that is only partially covered is still marked
processed.

## Events

| Event | Dispatched when | After commit |
| --- | --- | --- |
| `MemberEnrolled { member_id }` | After the enrollment transaction commits | Yes (`src/services/loyalty/enroll.rs:57-59`) |
| `MemberExpired { member_id }` | After each expiry transaction commits | Yes (`src/services/loyalty/expire.rs:92-95`) |

A dispatch failure returns an error after the write is already committed. For `expire`, a
dispatch failure stops the loop; the unprocessed entries stay due for the next run.

## Invariants

| Invariant | Failure when broken |
| --- | --- |
| The cached `points_balance` equals the sum of the member's entry deltas | A direct model write can drift the cache; `balance` still returns the true sum |
| Every entry delta is nonzero | A zero `Adjust` is rejected; `earn`/`redeem` are positive-checked; `expire` only writes a positive amount |
| `idempotency_key` is unique when set | A duplicate write returns `Database` until retried |
| An earn entry expires at most once | Only if the reference check races; serialize expiry |
| A member has at most one membership per contact and code | The unique indexes reject a racing duplicate |
| A tier is only assigned when active and reached | `evaluate_tier` filters `active`; `enroll` filters `threshold_points <= 0` |
| Inactive members cannot change their balance | `lock_member` rejects them in every writer |

## Concurrency and retries

- Different-key writers for one member serialize on the member row. The recomputation inside the
  lock means the last writer sees the earlier committed entries.
- Same-key writers do not serialize on the key; the unique index decides. Treat `Database` as a
  possible duplicate race and retry the read.
- Readers do not take the lock. `balance` can observe a state between two writers, but not a
  partially written entry, because each writer commits atomically.
- Enroll and tier creation have unlocked pre-checks. A unique violation must be handled by the
  caller as a duplicate.
- No retry policy exists in the package. Retries and backoff belong to the caller.

## Dependency direction

`markisaungu-laravel` is a consumer of `salakbali-laravel` (contacts) and
`dukupalembang-laravel` (tax rate validation). It calls their public services and never writes
their tables (`src/services/loyalty/mod.rs:32-44`, `src/services/loyalty/tiers.rs:1-17`). Its
public API exposes no types from either package: the member reference is its own `MemberId` and
`HasMember`, and errors wrap `laravel::Error` rather than a dependency error
(`src/integration.rs:11-43`, `src/error.rs:59-61`). Neither sibling knows this package.

## Sources

- `database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:1-52`
- `src/models/member.rs:1-27`, `src/models/tier.rs:1-25`, `src/models/point_entry.rs:1-56`
- `src/services/loyalty/`, `src/services/loyalty/mod.rs:21-77`
- `src/support/`, `src/error.rs:1-77`, `src/events.rs:1-17`, `src/integration.rs:1-49`
- `tests/loyalty.rs:1-418`, `tests/integration.rs:1-67`
