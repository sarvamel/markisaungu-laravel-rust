//! Integration tests for enrollment, earning, redemption, tiers, and expiry.

mod common;

use laravel::Application;
use laravel::time::Timestamp;
use markisaungu_laravel::{AdjustPoints, EarnPoints, Loyalty, MarkisaError, NewTier, PointKind, RedeemPoints, Tier};
use salakbali_laravel::{ContactKind, Contacts, NewContact};

async fn customer_budi() -> i64 {
    Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Budi"))
        .await
        .expect("customer")
        .id
}

async fn supplier() -> i64 {
    Contacts::new()
        .create(NewContact::new(ContactKind::Supplier, "Kopi Nusantara"))
        .await
        .expect("supplier")
        .id
}

async fn enroll(member_code: &str) -> i64 {
    Loyalty::new()
        .enroll(customer_budi().await, member_code)
        .await
        .expect("member")
        .id
}

async fn tier(name: &str, threshold: i64) -> Tier {
    Loyalty::new()
        .create_tier(NewTier::new(name, threshold))
        .await
        .expect("tier")
}

fn earn(member_id: i64, points: i64) -> EarnPoints {
    EarnPoints::new(member_id, points, "purchase")
}

#[laravel::test(app = common::create)]
async fn enrolls_a_customer(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let contact_id = customer_budi().await;

    let member = loyalty.enroll(contact_id, "MBR-001").await?;

    assert_eq!(member.contact_id, contact_id);
    assert_eq!(member.code, "MBR-001");
    assert_eq!(member.points_balance, 0);
    assert_eq!(member.tier_id, None);
    assert!(member.active);

    assert_eq!(
        loyalty.find_member_by_code("MBR-001").await?.map(|m| m.id),
        Some(member.id)
    );
    assert_eq!(
        loyalty.find_member_by_contact(contact_id).await?.map(|m| m.id),
        Some(member.id)
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_non_customers(_app: Application) -> laravel::Result<()> {
    let error = Loyalty::new().enroll(supplier().await, "MBR-X").await.unwrap_err();

    assert!(matches!(error, MarkisaError::NotCustomer(_)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_duplicate_contact_and_code(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let contact_id = customer_budi().await;

    loyalty.enroll(contact_id, "MBR-001").await?;

    let error = loyalty.enroll(contact_id, "MBR-002").await.unwrap_err();
    assert!(matches!(error, MarkisaError::DuplicateContact(_)));

    let error = loyalty.enroll(customer_budi().await, "MBR-001").await.unwrap_err();
    assert!(matches!(error, MarkisaError::DuplicateKey { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn earns_and_redeems_points(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-001").await;

    let entry = loyalty.earn(earn(member_id, 120)).await?;

    assert_eq!(entry.delta, 120);
    assert_eq!(loyalty.balance(member_id).await?, 120);
    assert_eq!(
        loyalty.find_member(member_id).await?.expect("member").points_balance,
        120
    );

    let spent = loyalty.redeem(RedeemPoints::new(member_id, 50, "free drink")).await?;

    assert_eq!(spent.delta, -50);
    assert_eq!(loyalty.balance(member_id).await?, 70);
    assert_eq!(loyalty.point_entries(member_id).await?.len(), 2);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_a_redemption_above_the_balance(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-001").await;

    loyalty.earn(earn(member_id, 30)).await?;

    let error = loyalty
        .redeem(RedeemPoints::new(member_id, 100, "free drink"))
        .await
        .unwrap_err();

    assert!(matches!(error, MarkisaError::InsufficientPoints { .. }));
    assert_eq!(loyalty.balance(member_id).await?, 30);
    assert_eq!(loyalty.point_entries(member_id).await?.len(), 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_non_positive_points(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-001").await;

    let error = loyalty.earn(earn(member_id, 0)).await.unwrap_err();

    assert!(matches!(error, MarkisaError::InvalidPoints(0)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn earning_with_the_same_key_is_idempotent(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-001").await;

    let first = loyalty
        .earn(earn(member_id, 100).idempotency_key("order:1:earn"))
        .await?;
    let second = loyalty
        .earn(earn(member_id, 100).idempotency_key("order:1:earn"))
        .await?;

    assert_eq!(first.id, second.id);
    assert_eq!(loyalty.balance(member_id).await?, 100);
    assert_eq!(loyalty.point_entries(member_id).await?.len(), 1);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn coupon_redeeming_with_the_same_key_is_idempotent(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-001").await;

    loyalty.earn(earn(member_id, 200)).await?;

    let request = || RedeemPoints::new(member_id, 80, "free drink").idempotency_key("order:2:redeem");

    let first = loyalty.redeem(request()).await?;
    let second = loyalty.redeem(request()).await?;

    assert_eq!(first.id, second.id);
    assert_eq!(loyalty.balance(member_id).await?, 120);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn evaluates_tiers_from_lifetime_earn_not_balance(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-001").await;

    let bronze = tier("bronze", 0).await;
    let silver = tier("silver", 500).await;
    let gold = tier("gold", 1_000).await;

    // Enroll before tiers existed, so evaluation starts at the base tier.
    assert_eq!(loyalty.evaluate_tier(member_id).await?.id, bronze.id);
    assert_eq!(
        loyalty.find_member(member_id).await?.expect("member").tier_id,
        Some(bronze.id)
    );

    loyalty.earn(earn(member_id, 700)).await?;
    assert_eq!(loyalty.evaluate_tier(member_id).await?.id, silver.id);

    // Spending points does not lower the tier.
    loyalty.redeem(RedeemPoints::new(member_id, 650, "free drink")).await?;
    assert_eq!(loyalty.balance(member_id).await?, 50);
    assert_eq!(loyalty.evaluate_tier(member_id).await?.id, silver.id);

    loyalty.earn(earn(member_id, 400)).await?;
    assert_eq!(loyalty.evaluate_tier(member_id).await?.id, gold.id);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn fails_to_evaluate_without_a_qualifying_tier(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-001").await;

    tier("silver", 500).await;

    let error = loyalty.evaluate_tier(member_id).await.unwrap_err();

    assert!(matches!(error, MarkisaError::NoTier(_)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn expires_points_after_their_deadline(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-001").await;

    let deadline: Timestamp = laravel::now().into();
    let later: Timestamp = laravel::now()
        .checked_add(std::time::Duration::from_secs(60))
        .unwrap()
        .timestamp();

    loyalty.earn(earn(member_id, 100).expires_at(deadline)).await?;
    loyalty.earn(earn(member_id, 50).expires_at(later)).await?;

    assert_eq!(loyalty.balance(member_id).await?, 150);

    let before: Timestamp = laravel::now()
        .checked_sub(std::time::Duration::from_secs(60))
        .unwrap()
        .timestamp();
    assert_eq!(loyalty.expire(before).await?, 0);
    assert_eq!(loyalty.balance(member_id).await?, 150);

    assert_eq!(loyalty.expire(deadline).await?, 1);
    assert_eq!(loyalty.balance(member_id).await?, 50);

    // Running again does not expire the same earn entry twice.
    assert_eq!(loyalty.expire(deadline).await?, 0);
    assert_eq!(loyalty.balance(member_id).await?, 50);

    let entries = loyalty.point_entries(member_id).await?;
    let expired = entries
        .iter()
        .find(|entry| entry.kind == markisaungu_laravel::PointKind::Expire)
        .expect("expire entry");

    assert_eq!(expired.delta, -100);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn expiration_never_takes_the_balance_below_zero(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-001").await;

    let deadline: Timestamp = laravel::now().into();

    loyalty.earn(earn(member_id, 100).expires_at(deadline)).await?;
    loyalty.redeem(RedeemPoints::new(member_id, 80, "free drink")).await?;

    assert_eq!(loyalty.balance(member_id).await?, 20);
    assert_eq!(loyalty.expire(deadline).await?, 1);
    assert_eq!(loyalty.balance(member_id).await?, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn inactive_members_cannot_earn(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-001").await;

    let mut member = loyalty.find_member(member_id).await?.expect("member");
    assert!(member.active);

    // Deactivate directly through the model, as an operator tool would.
    laravel::model::update!(member { active: false }).await?;

    let error = loyalty.earn(earn(member_id, 10)).await.unwrap_err();

    assert!(matches!(error, MarkisaError::MemberInactive(_)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn adjusts_points_up_and_down(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-ADJ").await;

    loyalty.earn(earn(member_id, 100)).await?;

    let up = loyalty
        .adjust(AdjustPoints::new(member_id, 50, "koreksi stok poin"))
        .await?;

    assert_eq!(up.kind, PointKind::Adjust);
    assert_eq!(up.delta, 50);
    assert_eq!(loyalty.balance(member_id).await?, 150);

    let down = loyalty
        .adjust(AdjustPoints::new(member_id, -30, "koreksi stok poin"))
        .await?;

    assert_eq!(down.delta, -30);
    assert_eq!(loyalty.balance(member_id).await?, 120);

    let member = loyalty.find_member(member_id).await?.expect("member");

    assert_eq!(member.points_balance, 120);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_an_adjustment_below_zero(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-ADJ-ZERO").await;

    loyalty.earn(earn(member_id, 10)).await?;

    let error = loyalty
        .adjust(AdjustPoints::new(member_id, -11, "koreksi"))
        .await
        .unwrap_err();

    assert!(matches!(error, MarkisaError::InsufficientPoints { .. }));
    assert_eq!(loyalty.balance(member_id).await?, 10);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn adjustments_do_not_count_toward_tiers(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-ADJ-TIER").await;
    let gold = tier("Gold", 100).await;

    loyalty.adjust(AdjustPoints::new(member_id, 500, "koreksi")).await?;

    let error = loyalty.evaluate_tier(member_id).await.unwrap_err();

    assert!(matches!(error, MarkisaError::NoTier(_)));

    loyalty.earn(earn(member_id, 100)).await?;

    let assigned = loyalty.evaluate_tier(member_id).await?;

    assert_eq!(assigned.id, gold.id);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deactivating_a_member_blocks_earning_and_redemption(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-OFF").await;

    let deactivated = loyalty.deactivate_member(member_id).await?;
    assert!(!deactivated.active);

    let again = loyalty.deactivate_member(member_id).await?;
    assert!(!again.active);

    let error = loyalty.earn(earn(member_id, 10)).await.unwrap_err();
    assert!(matches!(error, MarkisaError::MemberInactive(_)));

    let error = loyalty
        .redeem(RedeemPoints::new(member_id, 1, "tukar"))
        .await
        .unwrap_err();
    assert!(matches!(error, MarkisaError::MemberInactive(_)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deactivating_a_tier_removes_it_from_evaluation(_app: Application) -> laravel::Result<()> {
    let loyalty = Loyalty::new();
    let member_id = enroll("MBR-TIER").await;
    let gold = tier("Gold", 100).await;

    loyalty.earn(earn(member_id, 100)).await?;

    let deactivated = loyalty.set_tier_active(gold.id, false).await?;
    assert!(!deactivated.active);

    let error = loyalty.evaluate_tier(member_id).await.unwrap_err();
    assert!(matches!(error, MarkisaError::NoTier(_)));

    loyalty.set_tier_active(gold.id, true).await?;

    let assigned = loyalty.evaluate_tier(member_id).await?;

    assert_eq!(assigned.id, gold.id);

    Ok(())
}
