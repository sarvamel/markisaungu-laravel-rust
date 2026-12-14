# API

Scope: the public surface of `markisaungu-laravel` `0.1.1`. Version: `0.1.1` (`79a2c18`).
Mirrors: [docs/usage.md](../../../../docs/usage.md), [docs/errors.md](../../../../docs/errors.md).

Types below are the re-exports from `src/lib.rs:27-33`. `since` is not stated per item: the
repository has no tags and the changelog stops at `0.1.0`, so earlier availability cannot be
verified.

## Service

### `Loyalty`

A zero-sized, `Copy` service. Every method takes `&self`.

| Item | Value |
| --- | --- |
| Signature | `pub struct Loyalty;` |
| Constructor | `Loyalty::new() -> Self` |
| Traits | `Clone`, `Copy`, `Debug`, `Default` |
| Source | `src/services/loyalty/mod.rs:21-30` |

### `enroll`

| Item | Value |
| --- | --- |
| Signature | `async fn enroll(&self, contact_id: i64, code: &str) -> MarkisaResult<Member>` |
| Returns | The stored `Member` |
| Errors | `InvalidValue`, `ContactNotFound`, `NotCustomer`, `DuplicateContact`, `DuplicateKey`, `Database` |
| Source | `src/services/loyalty/enroll.rs:13-61` |

Validates the code, loads the contact, checks the two unique fields, assigns a free tier, inserts
the member in a transaction, and dispatches `MemberEnrolled` after commit.

### `earn`

| Item | Value |
| --- | --- |
| Signature | `async fn earn(&self, input: EarnPoints) -> MarkisaResult<PointEntry>` |
| Returns | The new or replayed `PointEntry` |
| Errors | `InvalidValue`, `InvalidPoints`, `MemberNotFound`, `MemberInactive`, `Overflow`, `Database` |
| Source | `src/services/loyalty/earn.rs:15-93` |

Locks the member, recomputes the balance and tier, writes an `Earn` entry, and updates the cache.
A replay by idempotency key returns the stored entry before locking.

### `redeem`

| Item | Value |
| --- | --- |
| Signature | `async fn redeem(&self, input: RedeemPoints) -> MarkisaResult<PointEntry>` |
| Returns | The new or replayed `PointEntry` |
| Errors | `InvalidValue`, `InvalidPoints`, `MemberNotFound`, `MemberInactive`, `InsufficientPoints`, `Overflow`, `Database` |
| Source | `src/services/loyalty/redeem.rs:16-91` |

Rejects an amount above the computed balance and writes a negative `Redeem` entry.

### `adjust`

| Item | Value |
| --- | --- |
| Signature | `async fn adjust(&self, input: AdjustPoints) -> MarkisaResult<PointEntry>` |
| Returns | The new or replayed `PointEntry` |
| Errors | `InvalidValue`, `InvalidPoints`, `MemberNotFound`, `MemberInactive`, `InsufficientPoints`, `Overflow`, `Database` |
| Source | `src/services/loyalty/adjust.rs:15-89` |

Writes a signed `Adjust` entry; the resulting balance must stay at or above zero.

### `expire`

| Item | Value |
| --- | --- |
| Signature | `async fn expire(&self, at: Timestamp) -> MarkisaResult<usize>` |
| Returns | Number of `expire` entries written |
| Errors | `MemberNotFound` is not returned for inactive members (they are skipped); `Overflow`, `Database` |
| Source | `src/services/loyalty/expire.rs:16-99` |

Processes every due earn entry in its own transaction, in ID order.

### `evaluate_tier`

| Item | Value |
| --- | --- |
| Signature | `async fn evaluate_tier(&self, member_id: i64) -> MarkisaResult<Tier>` |
| Returns | The assigned `Tier` |
| Errors | `MemberNotFound`, `MemberInactive`, `NoTier`, `Overflow`, `Database` |
| Source | `src/services/loyalty/evaluate_tier.rs:11-45` |

Sums positive `Earn` entries only and assigns the highest active tier reached.

### `balance`

| Item | Value |
| --- | --- |
| Signature | `async fn balance(&self, member_id: i64) -> MarkisaResult<i64>` |
| Returns | The sum of every `delta` for the member |
| Errors | `MemberNotFound`, `MemberInactive`, `Overflow`, `Database` |
| Source | `src/services/loyalty/balance.rs:8-23` |

Read-only; does not use the cached `points_balance`.

### `create_tier`

| Item | Value |
| --- | --- |
| Signature | `async fn create_tier(&self, input: NewTier) -> MarkisaResult<Tier>` |
| Returns | The new active `Tier` |
| Errors | `InvalidValue`, `InvalidPoints`, `InvalidRate`, `DuplicateKey`, `Database` |
| Source | `src/services/loyalty/tiers.rs:12-32` |

Validates the name, the non-negative threshold, and `earn_bps` through `TaxRate`.

### `deactivate_member`

| Item | Value |
| --- | --- |
| Signature | `async fn deactivate_member(&self, member_id: i64) -> MarkisaResult<Member>` |
| Returns | The member, now inactive |
| Errors | `MemberNotFound`, `Database` |
| Source | `src/services/loyalty/deactivate_member.rs:14-24` |

Idempotent: an already inactive member is returned unchanged. No reactivation method exists.

### `set_tier_active`

| Item | Value |
| --- | --- |
| Signature | `async fn set_tier_active(&self, tier_id: i64, active: bool) -> MarkisaResult<Tier>` |
| Returns | The updated `Tier` |
| Errors | `TierNotFound`, `Database` |
| Source | `src/services/loyalty/set_tier_active.rs:13-23` |

### Lookups

| Method | Signature | Source |
| --- | --- | --- |
| `find_member` | `async fn find_member(&self, member_id: i64) -> MarkisaResult<Option<Member>>` | `src/services/loyalty/find.rs:8-10` |
| `find_member_by_code` | `async fn find_member_by_code(&self, code: &str) -> MarkisaResult<Option<Member>>` | `src/services/loyalty/find.rs:13-20` |
| `find_member_by_contact` | `async fn find_member_by_contact(&self, contact_id: i64) -> MarkisaResult<Option<Member>>` | `src/services/loyalty/find.rs:23-28` |
| `point_entries` | `async fn point_entries(&self, member_id: i64) -> MarkisaResult<Vec<PointEntry>>` | `src/services/loyalty/find.rs:31-37` |
| `find_tier` | `async fn find_tier(&self, tier_id: i64) -> MarkisaResult<Option<Tier>>` | `src/services/loyalty/find.rs:40-42` |
| `active_tiers` | `async fn active_tiers(&self) -> MarkisaResult<Vec<Tier>>` | `src/services/loyalty/find.rs:45-51` |

`find_member_by_code` trims the input and returns `None` for an empty string. `active_tiers`
orders by `threshold_points desc`.

### Typed-ID helpers

| Method | Signature | Source |
| --- | --- | --- |
| `find_member_by_id` | `async fn find_member_by_id(&self, id: MemberId) -> MarkisaResult<Option<Member>>` | `src/services/loyalty/integration.rs:9-11` |
| `member_for` | `async fn member_for(&self, owner: &impl HasMember) -> MarkisaResult<Option<Member>>` | `src/services/loyalty/integration.rs:14-19` |
| `members_by_ids` | `async fn members_by_ids(&self, ids: &[MemberId]) -> MarkisaResult<Vec<Member>>` | `src/services/loyalty/integration.rs:22-34` |

`members_by_ids` returns an empty vector for an empty slice and orders results by ID.

## Models

### `Member`

| Field | Type | Notes |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `contact_id` | `i64` | Unique salakbali contact |
| `code` | `String` | Unique membership code |
| `tier_id` | `Option<i64>` | No foreign key |
| `points_balance` | `i64` | Cache, default `0` |
| `joined_at` | `Timestamp` | Set at enrollment |
| `active` | `bool` | Default `true` |
| `created_at`, `updated_at` | `Timestamp` | Managed by the framework |

Source: `src/models/member.rs:4-27`. Table: `markisaungu_members`.

### `Tier`

| Field | Type | Notes |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `name` | `String` | Unique, 1 to 255 bytes |
| `threshold_points` | `i64` | Lifetime earn needed, non-negative |
| `earn_bps` | `i64` | 0 to 10000, inert |
| `benefits` | `serde_json::Value` | Free-form JSON |
| `active` | `bool` | Default `true` |
| `created_at`, `updated_at` | `Timestamp` | Managed by the framework |

Source: `src/models/tier.rs:4-25`. Table: `markisaungu_tiers`.

### `PointEntry` and `PointKind`

| Field | Type | Notes |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `member_id` | `i64` | Cascade foreign key |
| `delta` | `i64` | Signed, nonzero |
| `kind` | `PointKind` | `Earn`, `Redeem`, `Expire`, `Adjust` |
| `reason` | `String` | 1 to 255 bytes |
| `reference` | `Option<String>` | Up to 255 bytes |
| `order_key` | `Option<String>` | Up to 255 bytes |
| `expires_at` | `Option<Timestamp>` | Only meaningful on `Earn` |
| `idempotency_key` | `Option<String>` | Unique, 1 to 191 bytes |
| `created_at` | `Timestamp` | Managed by the framework |

Source: `src/models/point_entry.rs:6-56`. Table: `markisaungu_point_entries`.

## Input builders

### `NewTier`

| Item | Value |
| --- | --- |
| Constructor | `NewTier::new(name, threshold_points)`, `earn_bps = 100`, benefits `{}` |
| Builder | `.earn_bps(i64)`, `.benefits(serde_json::Value)` |
| Source | `src/support/types/new_tier.rs:4-38` |

### `EarnPoints`

| Item | Value |
| --- | --- |
| Constructor | `EarnPoints::new(member_id, points, reason)` |
| Builder | `.reference(...)`, `.order_key(...)`, `.expires_at(Timestamp)`, `.idempotency_key(...)` |
| Source | `src/support/types/earn_points.rs:4-59` |

### `RedeemPoints`

| Item | Value |
| --- | --- |
| Constructor | `RedeemPoints::new(member_id, points, reason)` |
| Builder | `.reference(...)`, `.order_key(...)`, `.idempotency_key(...)` |
| Source | `src/support/types/redeem_points.rs:3-48` |

### `AdjustPoints`

| Item | Value |
| --- | --- |
| Constructor | `AdjustPoints::new(member_id, delta, reason)` |
| Builder | `.reference(...)`, `.idempotency_key(...)` |
| Source | `src/support/types/adjust_points.rs:3-39` |

## Integration surface

| Item | Value | Source |
| --- | --- | --- |
| `MEMBER_TABLE` | `"markisaungu_members"` | `src/integration.rs:6` |
| `MEMBER_COLUMN` | `"member_id"` | `src/integration.rs:9` |
| `MemberId` | Wraps `i64`, `new`, `get`, `From<i64>`, `Into<i64>` | `src/integration.rs:11-37` |
| `HasMember` | `fn member_id(&self) -> Option<MemberId>` | `src/integration.rs:39-43` |
| `member_column` | `fn member_column(table: &mut Blueprint)` adds a nullable indexed column | `src/integration.rs:45-49` |

## Events

| Event | Fields | Dispatched | Source |
| --- | --- | --- | --- |
| `MemberEnrolled` | `member_id: i64` | After the enrollment commit | `src/events.rs:5-10` |
| `MemberExpired` | `member_id: i64` | After each expiry entry commits | `src/events.rs:12-17` |

## Errors

`MarkisaError` has 14 variants; see [errors-and-pitfalls.md](errors-and-pitfalls.md) and
[docs/errors.md](../../../../docs/errors.md) for causes and recovery. `MarkisaResult<T>` is
`Result<T, MarkisaError>` (`src/error.rs:1-2`).

## Sources

- `src/lib.rs:27-33`
- `src/services/loyalty/` (one file per operation)
- `src/models/member.rs:4-27`, `src/models/tier.rs:4-25`, `src/models/point_entry.rs:6-56`
- `src/support/types/`, `src/integration.rs:6-49`, `src/events.rs:5-17`, `src/error.rs:1-77`
