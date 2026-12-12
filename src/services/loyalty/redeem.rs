use laravel::db::{self, Transaction};
use laravel::model::{create, update};

use crate::error::{MarkisaError, MarkisaResult};
use crate::models::{PointEntry, PointKind};
use crate::support::{RedeemPoints, normalize_idempotency, normalize_optional, normalize_text, positive};

use super::{Loyalty, lock_member};

impl Loyalty {
    /// Spends points from a member's balance.
    ///
    /// Rejects the redemption if the member does not have enough points.
    /// Repeating an idempotency key returns the existing point entry without
    /// deducting points again.
    pub async fn redeem(&self, input: RedeemPoints) -> MarkisaResult<PointEntry> {
        let RedeemPoints {
            member_id,
            points,
            reason,
            reference,
            order_key,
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

            let all_entries = PointEntry::query()
                .filter(PointEntry::member_id.eq(member.id))
                .get()
                .await?;

            let mut current_balance = 0i64;

            for e in &all_entries {
                current_balance = current_balance.checked_add(e.delta).ok_or(MarkisaError::Overflow)?;
            }

            if current_balance < points {
                return Err(MarkisaError::InsufficientPoints {
                    member: member.id,
                    balance: current_balance,
                    requested: points,
                }
                .into());
            }

            let delta = -points;

            let entry = create!(PointEntry {
                member_id: member.id,
                delta,
                kind: PointKind::Redeem,
                reason,
                reference,
                order_key,
                expires_at: None,
                idempotency_key,
                ..
            })
            .await?;

            let new_balance = current_balance.checked_sub(points).ok_or(MarkisaError::Overflow)?;

            update!(member {
                points_balance: new_balance
            })
            .await?;

            Ok(entry)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
