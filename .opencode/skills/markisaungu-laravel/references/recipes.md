# Recipes

Scope: complete tasks with `markisaungu-laravel` `0.1.1`. Version: `0.1.1` (`79a2c18`).
Mirrors: [docs/usage.md](../../../../docs/usage.md).

Each recipe is a full function. The examples assume the providers are registered and migrations
have run. `Loyalty` is zero-sized, so create it where needed.

## Recipe 1: Create a customer and enroll a member

```rust,no_run
use markisaungu_laravel::{Loyalty, MarkisaResult, NewTier};
use salakbali_laravel::{ContactKind, Contacts, NewContact, SalakResult};

async fn customer(name: &str) -> SalakResult<i64> {
    Ok(Contacts::new()
        .create(NewContact::new(ContactKind::Customer, name))
        .await?
        .id)
}

async fn enroll(contact_id: i64, code: &str) -> MarkisaResult<i64> {
    let loyalty = Loyalty::new();

    loyalty.create_tier(NewTier::new("bronze", 0)).await?;

    Ok(loyalty.enroll(contact_id, code).await?.id)
}
```

Steps:

1. Create or load a `ContactKind::Customer`. Enrollment never creates contacts.
2. Create a free tier if enrollment should assign one. Only active tiers with
   `threshold_points <= 0` qualify (`src/services/loyalty/enroll.rs:29-36`).
3. Call `enroll`. A duplicate contact or code is rejected before the insert
   (`src/services/loyalty/enroll.rs:17-27`).

Verify with `Loyalty::new().find_member_by_code(code)` returning the member, and
`balance(member.id)` returning `0`.

## Recipe 2: Award points for an order

```rust,no_run
use markisaungu_laravel::{EarnPoints, Loyalty, MarkisaResult};

async fn award(member_id: i64, order_key: &str, points: i64) -> MarkisaResult<i64> {
    let key = format!("earn:member:{member_id}:order:{order_key}");

    let entry = Loyalty::new()
        .earn(
            EarnPoints::new(member_id, points, "order")
                .order_key(order_key)
                .idempotency_key(key),
        )
        .await?;

    Ok(entry.id)
}
```

Steps:

1. Build the key from the operation, the member, and the order. The key namespace is global, so
   a bare order key can collide with another member or another operation
   (`src/services/loyalty/earn.rs:33-40`).
2. Call `earn`. The write locks the member, recomputes the balance and tier, and updates the
   cache (`src/services/loyalty/earn.rs:42-90`).
3. Call it twice with the same key and assert one entry and one balance change
   (`tests/loyalty.rs:150`).

Verify with `point_entries(member_id)` and count the new entries.

## Recipe 3: Redeem at checkout

```rust,no_run
use markisaungu_laravel::{Loyalty, MarkisaError, RedeemPoints};

async fn redeem(member_id: i64, order_key: &str, points: i64)
    -> Result<(), MarkisaError>
{
    let loyalty = Loyalty::new();
    let key = format!("redeem:member:{member_id}:order:{order_key}");

    match loyalty
        .redeem(RedeemPoints::new(member_id, points, "checkout").order_key(order_key).idempotency_key(key))
        .await
    {
        Ok(_) => Ok(()),
        Err(MarkisaError::InsufficientPoints { balance, .. }) => {
            eprintln!("only {balance} points available");
            Ok(())
        }
        Err(error) => Err(error),
    }
}
```

Steps:

1. Read `balance(member_id)` first if the UI must show the amount; the write checks again
   (`src/services/loyalty/redeem.rs:55-62`).
2. Send a positive amount. Zero or negative returns `InvalidPoints`
   (`src/services/loyalty/redeem.rs:26`).
3. Handle `InsufficientPoints` as a business outcome, not a server error.

Verify with two calls using the same key: the second returns the first entry and does not deduct
again (`tests/loyalty.rs:169`).

## Recipe 4: Define tiers and evaluate a member

```rust,no_run
use markisaungu_laravel::{Loyalty, MarkisaResult, NewTier, Tier};

async fn define_tiers() -> MarkisaResult<()> {
    let loyalty = Loyalty::new();

    loyalty.create_tier(NewTier::new("bronze", 0)).await?;
    loyalty.create_tier(NewTier::new("silver", 500)).await?;
    loyalty.create_tier(NewTier::new("gold", 1_000)).await?;

    Ok(())
}

async fn evaluate(member_id: i64) -> MarkisaResult<Tier> {
    Loyalty::new().evaluate_tier(member_id).await
}
```

Steps:

1. Create tiers with distinct thresholds. Ties are not deterministic because the query orders
   only by `threshold_points desc` (`src/services/loyalty/evaluate_tier.rs:28-33`).
2. Award points with `earn`; the tier is updated in the same transaction.
3. Call `evaluate_tier` after any manual adjustment to get the tier of record. It counts only
   positive `Earn` entries (`src/services/loyalty/evaluate_tier.rs:20-26`).

Verify with the test at `tests/loyalty.rs:187`: a member earns 700, spends 650, and stays silver
because the tier uses lifetime earned points.

## Recipe 5: Expire due points from a worker

```rust,no_run
use laravel::time::Timestamp;
use markisaungu_laravel::{Loyalty, MarkisaResult};

async fn expire_due() -> MarkisaResult<usize> {
    let at: Timestamp = laravel::now().into();

    Loyalty::new().expire(at).await
}
```

Steps:

1. Grant points with `.expires_at(deadline)` (`src/support/types/earn_points.rs:48-52`).
2. Run `expire(now)` from one scheduled worker. The method processes each due earn entry in its
   own transaction (`src/services/loyalty/expire.rs:30-90`).
3. Treat the return value as the number of expire entries written, not a balance delta.

Verify by running it twice with the same timestamp: the second call returns `0`
(`tests/loyalty.rs:257`).

Two limits to enforce in the worker:

- Expiry is capped at the current balance and the earn entry is marked done; the remainder is
  never expired later (`src/services/loyalty/expire.rs:60-77`).
- Concurrent runs can double-write because `reference` has no unique index. Use one worker or a
  lock around the call (`database/migrations/2027_01_10_000700_markisaungu_create_loyalty_tables.rs:42`).

## Recipe 6: Correct a balance as an operator

```rust,no_run
use markisaungu_laravel::{AdjustPoints, Loyalty, MarkisaResult};

async fn correct(member_id: i64, delta: i64, ticket: &str) -> MarkisaResult<()> {
    let key = format!("adjust:member:{member_id}:ticket:{ticket}");

    Loyalty::new()
        .adjust(AdjustPoints::new(member_id, delta, "operator correction").idempotency_key(key))
        .await?;

    Ok(())
}
```

Steps:

1. Use a nonzero delta. Positive adds, negative removes (`src/services/loyalty/adjust.rs:24-26`).
2. Keep the result at or above zero; otherwise `InsufficientPoints` is returned
   (`src/services/loyalty/adjust.rs:55-64`).
3. Remember that a positive adjustment is counted by the next `earn` tier recalculation but not
   by `evaluate_tier` (`src/services/loyalty/earn.rs:65-80`,
   `src/services/loyalty/evaluate_tier.rs:20-26`).

Verify with `balance` and with `point_entries` showing one `Adjust` entry.

## Recipe 7: Deactivate a member and retire a tier

```rust,no_run
use markisaungu_laravel::{Loyalty, MarkisaResult};

async fn retire(member_id: i64, tier_id: i64) -> MarkisaResult<()> {
    let loyalty = Loyalty::new();

    loyalty.deactivate_member(member_id).await?;
    loyalty.set_tier_active(tier_id, false).await?;

    Ok(())
}
```

Steps:

1. `deactivate_member` is idempotent and keeps the history
   (`src/services/loyalty/deactivate_member.rs:14-24`).
2. `set_tier_active(false)` removes the tier from evaluation but keeps the row
   (`src/services/loyalty/set_tier_active.rs:13-23`).
3. After deactivation, `balance` returns `MemberInactive`; read `find_member` for the cached row
   (`src/services/loyalty/balance.rs:9`).

Verify with `find_member(member_id).active == false` and `active_tiers()` no longer containing the
retired tier.

## Recipe 8: Add a member reference to a consumer table

```rust,no_run
use laravel::db::schema::Blueprint;
use markisaungu_laravel::{HasMember, Loyalty, MarkisaResult, Member, MemberId, member_column};

struct Order {
    id: i64,
    member_id: Option<i64>,
}

impl HasMember for Order {
    fn member_id(&self) -> Option<MemberId> {
        self.member_id.map(MemberId::new)
    }
}

fn orders_table(table: &mut Blueprint) {
    table.id();
    member_column(table);
}

async fn member_of(order: &Order) -> MarkisaResult<Option<Member>> {
    Loyalty::new().member_for(order).await
}
```

Steps:

1. Add `member_column(table)` to the consumer migration; it adds a nullable indexed `member_id`
   and no foreign key (`src/integration.rs:45-49`).
2. Store the member ID on the consumer row in the same transaction as the order write.
3. Resolve it with `member_for` or `members_by_ids`; never query the loyalty tables directly
   (`src/services/loyalty/integration.rs:7-34`).

Verify with the contract tests at `tests/integration.rs:21` and `tests/integration.rs:49`.

## Recipe 9: One order end to end

```rust,no_run
use markisaungu_laravel::{EarnPoints, Loyalty, MarkisaResult, NewTier, RedeemPoints};

async fn order(contact_id: i64, order_key: &str) -> MarkisaResult<i64> {
    let loyalty = Loyalty::new();

    loyalty.create_tier(NewTier::new("bronze", 0)).await?;
    loyalty.create_tier(NewTier::new("gold", 1_000)).await?;

    let member = loyalty.enroll(contact_id, &format!("MBR-{order_key}")).await?;

    loyalty
        .earn(
            EarnPoints::new(member.id, 700, "order")
                .order_key(order_key)
                .idempotency_key(format!("earn:member:{}:order:{order_key}", member.id)),
        )
        .await?;

    loyalty
        .redeem(
            RedeemPoints::new(member.id, 200, "drink")
                .order_key(order_key)
                .idempotency_key(format!("redeem:member:{}:order:{order_key}", member.id)),
        )
        .await?;

    let balance = loyalty.balance(member.id).await?;

    assert_eq!(balance, 500);

    Ok(member.id)
}
```

Expected: balance `500`, one `Earn` entry, one `Redeem` entry, and the tier set to bronze until
lifetime earned points reach 1,000 (`src/services/loyalty/evaluate_tier.rs:28-34`).

## Sources

- `src/services/loyalty/`: operation files cited in each recipe
- `src/support/types/`: builders and defaults
- `src/integration.rs:6-49`
- `tests/loyalty.rs:45-418`, `tests/integration.rs:20-67`
