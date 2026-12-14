# Errors

Every `Loyalty` method returns `MarkisaResult<T>`, which is `Result<T, MarkisaError>`
(`src/error.rs:1-2`). `MarkisaError` has 14 variants and is the only error type the caller
matches (`src/error.rs:4-62`).

## Error shape

```rust,no_run
use markisaungu_laravel::{Loyalty, MarkisaError, RedeemPoints};

async fn redeem(member_id: i64) -> Result<(), MarkisaError> {
    match Loyalty::new().redeem(RedeemPoints::new(member_id, 80, "free drink")).await {
        Ok(_entry) => Ok(()),
        Err(MarkisaError::InsufficientPoints { member, balance, requested }) => {
            eprintln!("member {member}: balance {balance}, requested {requested}");
            Ok(())
        }
        Err(error) => Err(error),
    }
}
```

`MarkisaError` derives `Clone` and `Debug`, implements `std::error::Error` through `thiserror`,
and does not implement `PartialEq` (`src/error.rs:5`). Match on the variant; do not compare
errors with `==`. It also does not implement `Serialize`, so map it to a response type before
returning it from an HTTP handler.

The `Display` text is the `#[error(...)]` string on each variant. For example,
`InsufficientPoints` renders `member {member} has {balance} points but {requested} were requested`
(`src/error.rs:50-58`).

## Errors

`Since` is not stated per variant: the changelog stops at `0.1.0` and does not enumerate the
error surface, so the history before `0.1.1` cannot be verified from the repository. All
variants below are present at `0.1.1` (commit `79a2c18`).

### `InvalidValue`

| Item | Value |
| --- | --- |
| Cause | A code, reason, reference, order key, or idempotency key is empty or too long after trimming, or a code or idempotency key contains whitespace |
| Retryable | No |
| Recovery | Trim the value, shorten it, or remove whitespace; see the limits below |
| Source | `src/error.rs:8-12` |

Limits: code 1 to 64 bytes with no whitespace (`src/support/normalize_code.rs:3-15`), reason 1
to 255 bytes (`src/support/normalize_text.rs:3-15`), optional reference and order key up to 255
bytes (`src/support/normalize_optional.rs:3-22`), idempotency key 1 to 191 bytes with no
whitespace (`src/support/normalize_idempotency.rs:3-19`). A too-long tier name is also
`InvalidValue` because the name uses `normalize_text`
(`src/services/loyalty/tiers.rs:13`).

### `InvalidPoints`

| Item | Value |
| --- | --- |
| Cause | `earn` or `redeem` receives zero or a negative amount; `adjust` receives delta `0`; `create_tier` receives a negative threshold |
| Retryable | No |
| Recovery | Send a positive amount for earn and redeem, a nonzero delta for adjust, and a threshold of `0` or more |
| Source | `src/error.rs:13-15`, `src/support/positive.rs:3-9`, `src/support/non_negative.rs:3-9`, `src/services/loyalty/adjust.rs:24-26` |

### `InvalidRate`

| Item | Value |
| --- | --- |
| Cause | `NewTier.earn_bps` is outside `0..=10000` |
| Retryable | No |
| Recovery | Pass basis points in `0..=10000`; `100` is one percent |
| Source | `src/error.rs:16-18`, `src/services/loyalty/tiers.rs:15-17` |

### `Overflow`

| Item | Value |
| --- | --- |
| Cause | A balance or lifetime total would exceed `i64` |
| Retryable | No |
| Recovery | Split or correct the entries; the package never wraps a number |
| Source | `src/error.rs:19-21` |

### `ContactNotFound`

| Item | Value |
| --- | --- |
| Cause | `enroll` receives a contact ID that `salakbali-laravel` does not return |
| Retryable | No |
| Recovery | Create the contact first or fix the ID |
| Source | `src/error.rs:22-24`, `src/services/loyalty/mod.rs:32-37` |

### `NotCustomer`

| Item | Value |
| --- | --- |
| Cause | The contact exists but its kind is `Supplier` or `Staff` |
| Retryable | No |
| Recovery | Enroll only `ContactKind::Customer` contacts |
| Source | `src/error.rs:25-27`, `src/services/loyalty/mod.rs:39-41` |

### `MemberNotFound`

| Item | Value |
| --- | --- |
| Cause | A member ID does not exist for `earn`, `redeem`, `adjust`, `evaluate_tier`, `balance`, or `deactivate_member` |
| Retryable | No |
| Recovery | Enroll first; `find_member` returns `None` without this error |
| Source | `src/error.rs:28-30`, `src/services/loyalty/mod.rs:46-52` |

### `MemberInactive`

| Item | Value |
| --- | --- |
| Cause | The member is deactivated and the call needs an active member |
| Retryable | No |
| Recovery | Stop using the member, or reactivate `active` through the model if the operator intends it; no method exists |
| Source | `src/error.rs:31-33`, `src/services/loyalty/mod.rs:54-77` |

`earn`, `redeem`, `adjust`, `evaluate_tier`, and `balance` return this error. Lookups do not
(`src/services/loyalty/find.rs:7-51`).

### `TierNotFound`

| Item | Value |
| --- | --- |
| Cause | `set_tier_active` receives an unknown tier ID |
| Retryable | No |
| Recovery | Read `active_tiers()` or `find_tier` and use an existing ID |
| Source | `src/error.rs:34-36`, `src/services/loyalty/set_tier_active.rs:14-18` |

### `NoTier`

| Item | Value |
| --- | --- |
| Cause | `evaluate_tier` finds no active tier whose threshold is at or below the lifetime earned total |
| Retryable | No |
| Recovery | Create an active tier at or below the total, or earn more points; the existing `tier_id` is left unchanged |
| Source | `src/error.rs:37-39`, `src/services/loyalty/evaluate_tier.rs:28-34` |

### `DuplicateKey`

| Item | Value |
| --- | --- |
| Cause | A member code already exists, or a tier name already exists |
| Retryable | No |
| Recovery | Read the existing row with `find_member_by_code` or `find_tier`; pick another value |
| Source | `src/error.rs:40-45`, `src/services/loyalty/enroll.rs:25-27`, `src/services/loyalty/tiers.rs:19-21` |

A concurrent insert that passes the unlocked pre-check surfaces as `Database` from the unique
index, not as `DuplicateKey` (`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:8`,
`:21`).

### `DuplicateContact`

| Item | Value |
| --- | --- |
| Cause | The contact already has a membership |
| Retryable | No |
| Recovery | Find it with `find_member_by_contact` and reuse it |
| Source | `src/error.rs:46-48`, `src/services/loyalty/enroll.rs:17-23` |

### `InsufficientPoints`

| Item | Value |
| --- | --- |
| Cause | A redemption exceeds the computed balance, or an adjustment would take the balance below zero |
| Retryable | No |
| Recovery | Reduce the amount or earn more points; read `balance` first |
| Source | `src/error.rs:49-58`, `src/services/loyalty/redeem.rs:55-62`, `src/services/loyalty/adjust.rs:57-64` |

The fields are `member`, `balance`, and `requested`. For a negative adjustment, `requested` is
the absolute delta (`src/services/loyalty/adjust.rs:61`).

### `Database`

| Item | Value |
| --- | --- |
| Cause | The framework failed, a dependency failed, a unique index rejected a race, or a transaction returned a non-loyalty error |
| Retryable | Sometimes; a constraint violation needs a read-and-retry, a transient connection error can retry |
| Recovery | Inspect the inner `laravel::Error`; for a duplicate race, read the existing row; otherwise apply the application's database retry policy |
| Source | `src/error.rs:59-61`, `src/error.rs:64-77` |

`Database` is the catch-all. `enroll` maps a `salakbali-laravel` lookup failure into it
(`src/services/loyalty/mod.rs:36`), and `unpack` converts any non-`MarkisaError` that crossed a
transaction boundary into it (`src/error.rs:70-77`).

## Drift in tier recalculation

`earn` recomputes `tier_id` with a loop that counts every positive `delta`, without checking
`kind` (`src/services/loyalty/earn.rs:65-80`). `evaluate_tier` counts only `kind == Earn`
entries (`src/services/loyalty/evaluate_tier.rs:20-26`). A positive `Adjust` entry is therefore
in the total during `earn` but out of it during `evaluate_tier`.

Observed path at `0.1.1`:

1. `adjust(member, 500)` writes a positive `Adjust` entry.
2. `earn(member, 1)` counts 501 and can assign a tier whose threshold is at most 501.
3. `evaluate_tier(member)` counts only the 1 earned point and can return `NoTier` or a lower
   tier.

The test `tests/loyalty.rs:354` covers the `evaluate_tier` side only. Until the package unifies
the filter, either avoid positive adjustments before tier evaluation or call `evaluate_tier`
after any adjustment and treat its result as the tier of record. Recorded as D-001 in the
skill's [evidence](../.opencode/skills/markisaungu-laravel/references/evidence.md).

## Failure handling checklist

- Match the variant, not the message; the message text can change between versions.
- Treat `Database` as two cases: a duplicate race (read and continue) and a real store failure
  (retry or surface).
- Never retry `InsufficientPoints`, `InvalidValue`, `InvalidPoints`, `InvalidRate`, or the
  duplicate variants without changing the input.
- On `MemberInactive`, do not attempt `earn` or `redeem`; the member history is read-only
  through the service.
- On `NoTier`, check `active_tiers()` before creating a duplicate tier name.

## Sources

- `src/error.rs:1-77`
- `src/services/loyalty/enroll.rs:13-61`, `src/services/loyalty/earn.rs:15-93`, `src/services/loyalty/redeem.rs:16-91`,
  `src/services/loyalty/adjust.rs:15-89`, `src/services/loyalty/expire.rs:16-99`, `src/services/loyalty/evaluate_tier.rs:11-45`, `src/services/loyalty/balance.rs:8-23`,
  `src/services/loyalty/tiers.rs:12-32`, `src/services/loyalty/deactivate_member.rs:14-24`, `src/services/loyalty/set_tier_active.rs:13-23`, `src/services/loyalty/mod.rs:32-77`
- `src/support/normalize_code.rs:1-15`, `src/support/normalize_text.rs:1-15`,
  `src/support/normalize_optional.rs:1-22`, `src/support/normalize_idempotency.rs:1-19`, `src/support/positive.rs:1-9`,
  `src/support/non_negative.rs:1-9`
- `database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:4-52`
- `tests/loyalty.rs:354`
