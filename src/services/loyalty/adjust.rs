use laravel::db::{self, Transaction};
use laravel::model::{create, update};

use crate::error::{MarkisaError, MarkisaResult};
use crate::models::{PointEntry, PointKind};
use crate::support::{AdjustPoints, normalize_idempotency, normalize_optional, normalize_text};

use super::{Loyalty, lock_member};

impl Loyalty {
    /// Corrects a member's balance by a signed amount.
    ///
    /// The adjustment never takes the balance below zero. Repeating an
    /// idempotency key returns the existing entry without changing the balance.
    pub async fn adjust(&self, input: AdjustPoints) -> MarkisaResult<PointEntry> {
        let AdjustPoints {
            member_id,
            delta,
            reason,
            reference,
            idempotency_key,
        } = input;

        if delta == 0 {
            return Err(MarkisaError::InvalidPoints(delta));
        }

        let reason = normalize_text(&reason)?;
        let reference = normalize_optional(reference)?;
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

            let entries = PointEntry::query()
                .filter(PointEntry::member_id.eq(member.id))
                .get()
                .await?;

            let mut current_balance = 0i64;

            for entry in &entries {
                current_balance = current_balance.checked_add(entry.delta).ok_or(MarkisaError::Overflow)?;
            }

            let new_balance = current_balance.checked_add(delta).ok_or(MarkisaError::Overflow)?;

            if new_balance < 0 {
                return Err(MarkisaError::InsufficientPoints {
                    member: member.id,
                    balance: current_balance,
                    requested: delta.saturating_neg(),
                }
                .into());
            }

            let entry = create!(PointEntry {
                member_id: member.id,
                delta,
                kind: PointKind::Adjust,
                reason,
                reference,
                order_key: None,
                expires_at: None,
                idempotency_key,
                ..
            })
            .await?;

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
