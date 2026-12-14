# Errors and pitfalls

Scope: failure modes, error variants, and integration traps in `markisaungu-laravel` `0.1.1`.
Version: `0.1.1` (`79a2c18`). Mirrors: [docs/errors.md](../../../../docs/errors.md),
[docs/usage.md](../../../../docs/usage.md#failure-modes).

## Error type

`MarkisaResult<T> = Result<T, MarkisaError>`. `MarkisaError` derives `Clone` and `Debug`,
implements `std::error::Error` through `thiserror`, and does not implement `PartialEq` or
`Serialize` (`src/error.rs:1-62`). Match variants; never compare with `==` or serialize the error
directly.

```rust,no_run
use markisaungu_laravel::{Loyalty, MarkisaError, RedeemPoints};

async fn redeem(member_id: i64) -> Result<(), MarkisaError> {
    match Loyalty::new().redeem(RedeemPoints::new(member_id, 80, "drink")).await {
        Ok(_) => Ok(()),
        Err(MarkisaError::InsufficientPoints { balance, requested, .. }) => {
            eprintln!("balance {balance}, requested {requested}");
            Ok(())
        }
        Err(error) => Err(error),
    }
}
```

## Variant table

| Variant | Cause | Retryable | Recovery | Source |
| --- | --- | --- | --- | --- |
| `InvalidValue` | Code 1 to 64 bytes no whitespace, reason 1 to 255 bytes, reference/order key up to 255 bytes, idempotency key 1 to 191 bytes no whitespace | No | Fix the input | `src/error.rs:8-12`, `src/support/` |
| `InvalidPoints` | Zero or negative earn/redeem, zero adjust delta, negative threshold | No | Use a positive amount or nonzero delta | `src/error.rs:13-15` |
| `InvalidRate` | `earn_bps` outside `0..=10000` | No | Use basis points in range | `src/error.rs:16-18` |
| `Overflow` | Balance or lifetime total exceeds `i64` | No | Correct or split entries | `src/error.rs:19-21` |
| `ContactNotFound` | `enroll` with an unknown contact | No | Create the contact first | `src/error.rs:22-24` |
| `NotCustomer` | Contact is `Supplier` or `Staff` | No | Enroll only customers | `src/error.rs:25-27` |
| `MemberNotFound` | Unknown member ID on a member operation | No | Enroll first | `src/error.rs:28-30` |
| `MemberInactive` | Member is deactivated | No | Reactivate through the model or stop | `src/error.rs:31-33` |
| `TierNotFound` | `set_tier_active` with an unknown tier | No | Read `active_tiers` | `src/error.rs:34-36` |
| `NoTier` | No active tier at or below the lifetime earn total | No | Create or activate a tier, or earn more | `src/error.rs:37-39` |
| `DuplicateKey` | Existing member code or tier name | No | Read the existing row | `src/error.rs:40-45` |
| `DuplicateContact` | Contact already has a membership | No | Reuse the member | `src/error.rs:46-48` |
| `InsufficientPoints` | Redemption above balance or adjustment below zero | No | Reduce the amount | `src/error.rs:49-58` |
| `Database` | Framework, dependency, unique-index race, or transaction error | Sometimes | Inspect the inner error; read and retry on a duplicate | `src/error.rs:59-77` |

`Since` is omitted: the changelog stops at `0.1.0`, so earlier availability cannot be verified.
All variants are present at `0.1.1`.

## Pitfall: the idempotency key is global

Symptom: a `redeem` call returns an `Earn` entry for a different member.

Cause: the lookup filters by `idempotency_key` alone, and the unique index spans the whole
table (`src/services/loyalty/earn.rs:33-40`,
`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:45`).

Fix: build keys from operation, member, and source, for example
`earn:member:{id}:order:{key}` and `redeem:member:{id}:order:{key}`.

## Pitfall: same-key concurrency returns `Database`

Symptom: two concurrent requests with the same key, one succeeds and the other returns
`Database` with a unique violation.

Cause: both miss the lookup before either commits; the unique index rejects the second
(`src/services/loyalty/earn.rs:33-40`, `src/error.rs:70-77`).

Fix: treat `Database` as a possible duplicate race, read the existing entry by key, and continue.

## Pitfall: duplicate enrollment surfaces as `Database`

Symptom: a concurrent second enrollment returns `Database`, not `DuplicateContact`.

Cause: the duplicate checks run outside a lock; the unique index is the final guard
(`src/services/loyalty/enroll.rs:17-27`).

Fix: on `Database`, retry `find_member_by_contact` or `find_member_by_code` before returning an
error.

## Pitfall: expecting `complete`-style idempotency on replay fields

Symptom: a replay with the same key but different points or reason returns the first entry
unchanged.

Cause: the lookup is by key only and returns the stored entry before any validation
(`src/services/loyalty/earn.rs:33-40`, `src/services/loyalty/redeem.rs:33-40`,
`src/services/loyalty/adjust.rs:33-40`).

Fix: treat the key as the identity of the request; never reuse it for a different payload.

## Pitfall: positive adjustments inflate the tier during `earn`

Symptom: `evaluate_tier` returns `NoTier` or a lower tier than the member's `tier_id`.

Cause: `earn` counts every positive delta, `evaluate_tier` counts only `Earn` entries
(`src/services/loyalty/earn.rs:65-80`, `src/services/loyalty/evaluate_tier.rs:20-26`).

Fix: call `evaluate_tier` after adjustments and treat its result as the tier of record, or avoid
positive adjustments before evaluation. See the drift entry D-001.

## Pitfall: expiry silently loses the remainder

Symptom: an earn entry worth 100 produces only a 20 point expire entry, and no later run expires
the other 80.

Cause: the amount is capped at the balance, then the earn entry is marked done by reference
(`src/services/loyalty/expire.rs:60-77`).

Fix: accept the cap as policy, or run expiry before large redemptions. The package gives no way
to expire the remainder later.

## Pitfall: concurrent expiry double-writes

Symptom: two `expire` workers write duplicate expire entries.

Cause: the reference check is a plain query and `reference` has no unique index
(`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:42`).

Fix: run expiry from one worker, or serialize it with an application lock.

## Pitfall: `balance` fails for an inactive member

Symptom: `balance` returns `MemberInactive` although the history exists.

Cause: `balance` uses `active_member`, which rejects the inactive flag
(`src/services/loyalty/balance.rs:9`, `src/services/loyalty/mod.rs:54-62`).

Fix: read `find_member(member_id).points_balance` for the cache, or sum `point_entries`
yourself for the true value. Do not reactivate just to read a balance.

## Pitfall: `NoTier` does not demote

Symptom: `evaluate_tier` returns `NoTier` but `member.tier_id` still names a tier.

Cause: the function returns the error before any update; the previous value is untouched
(`src/services/loyalty/evaluate_tier.rs:28-34`).

Fix: treat `NoTier` as "no tier qualifies now" and decide whether to clear `tier_id` in
application code.

## Pitfall: `find_member_by_code` does not validate

Symptom: a code with spaces or more than 64 bytes returns `Ok(None)` instead of a validation
error.

Cause: the lookup trims and queries; it never calls `normalize_code`
(`src/services/loyalty/find.rs:13-20`).

Fix: validate codes at the boundary that accepts user input.

## Pitfall: assuming `earn_bps` changes earning

Symptom: a tier with `earn_bps = 150` still grants the points passed to `earn`.

Cause: `earn_bps` is validated and stored, but no method reads it
(`src/models/tier.rs:13-15`).

Fix: compute point awards in the caller until a later version uses the rate.

## Pitfall: event dispatch failure after a committed write

Symptom: an `enroll` or `expire` call returns an error, but the member or expire entry exists.

Cause: events dispatch after the transaction commits
(`src/services/loyalty/enroll.rs:57-59`, `src/services/loyalty/expire.rs:92-95`).

Fix: treat the write as committed and make listeners idempotent.

## Sources

- `src/error.rs:1-77`
- `src/services/loyalty/enroll.rs:13-61`, `src/services/loyalty/earn.rs:15-93`, `src/services/loyalty/redeem.rs:16-91`,
  `src/services/loyalty/adjust.rs:15-89`, `src/services/loyalty/expire.rs:16-99`, `src/services/loyalty/evaluate_tier.rs:11-45`, `src/services/loyalty/balance.rs:8-23`,
  `src/services/loyalty/find.rs:7-51`, `src/services/loyalty/mod.rs:32-77`
- `src/support/normalize_code.rs:1-15`, `src/support/normalize_text.rs:1-15`,
  `src/support/normalize_optional.rs:1-22`, `src/support/normalize_idempotency.rs:1-19`, `src/support/positive.rs:1-9`,
  `src/support/non_negative.rs:1-9`
- `database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:4-52`
- `tests/loyalty.rs:150`, `tests/loyalty.rs:169`, `tests/loyalty.rs:354`
