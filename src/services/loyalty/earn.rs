use laravel::db::{self, Transaction};
use laravel::model::{create, update};

use crate::error::{MarkisaError, MarkisaResult};
use crate::models::{PointEntry, PointKind, Tier};
use crate::support::{EarnPoints, normalize_idempotency, normalize_optional, normalize_text, positive};

use super::{Loyalty, lock_member};

impl Loyalty {
    /// Awards points to a member and re-evaluates their tier level.
    ///
    /// Repeating an idempotency key returns the existing point entry without
    /// awarding points again.
    pub async fn earn(&self, input: EarnPoints) -> MarkisaResult<PointEntry> {
        let EarnPoints {
            member_id,
            points,
            reason,
            reference,
            order_key,
            expires_at,
            idempotency_key,
        } = input;

        let points = positive(points)?;
        let reason = normalize_text(&reason)?;
        let reference = normalize_optional(reference)?;
        let order_key = normalize_optional(order_key)?;
        let idempotency_key = normalize_idempotency(idempotency_key)?;

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<PointEntry> {
            if let Some(ref key) = idempotency_key
                && let Some(entry) = PointEntry::query()
                    .filter(PointEntry::idempotency_key.eq(key.as_str()))
                    .first()
                    .await?
            {
                return Ok(entry);
            }

            let mut member = lock_member(member_id).await?;

            let entry = create!(PointEntry {
                member_id: member.id,
                delta: points,
                kind: PointKind::Earn,
                reason,
                reference,
                order_key,
                expires_at,
                idempotency_key,
                ..
            })
            .await?;

            let all_entries = PointEntry::query()
                .filter(PointEntry::member_id.eq(member.id))
                .get()
                .await?;

            let mut balance = 0i64;
            let mut lifetime_earn = 0i64;

            for e in &all_entries {
                balance = balance.checked_add(e.delta).ok_or(MarkisaError::Overflow)?;

                if e.delta > 0 {
                    lifetime_earn = lifetime_earn.checked_add(e.delta).ok_or(MarkisaError::Overflow)?;
                }
            }

            let new_tier = Tier::query()
                .filter(Tier::active.eq(true))
                .filter(Tier::threshold_points.le(lifetime_earn))
                .order_by(Tier::threshold_points.desc())
                .first()
                .await?;

            let tier_id = new_tier.map(|t| t.id);

            update!(member {
                points_balance: balance,
                tier_id: tier_id
            })
            .await?;

            Ok(entry)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
