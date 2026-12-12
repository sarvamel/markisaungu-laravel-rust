use laravel::db::{self, Transaction};
use laravel::model::{create, update};
use laravel::time::Timestamp;

use crate::error::{MarkisaError, MarkisaResult};
use crate::events::MemberExpired;
use crate::models::{PointEntry, PointKind};

use super::{Loyalty, lock_member};

impl Loyalty {
    /// Expire points from earn entries that have reached `at`.
    ///
    /// Writes an `expire` entry for each eligible unexpired earn entry up to the
    /// member's remaining balance. Returns the number of entries written.
    pub async fn expire(&self, at: Timestamp) -> MarkisaResult<usize> {
        let eligible = PointEntry::query()
            .filter(PointEntry::kind.eq(PointKind::Earn))
            .filter(PointEntry::expires_at.is_not_null())
            .filter(PointEntry::expires_at.le(at))
            .order_by(PointEntry::id)
            .get()
            .await?;

        let mut expired_count = 0usize;

        for earn_entry in eligible {
            let ref_key = format!("expire:entry:{}", earn_entry.id);

            let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<Option<i64>> {
                if PointEntry::query()
                    .filter(PointEntry::reference.eq(ref_key.as_str()))
                    .exists()
                    .await?
                {
                    return Ok(None);
                }

                let mut member = match lock_member(earn_entry.member_id).await {
                    Ok(m) => m,
                    Err(MarkisaError::MemberInactive(_)) => return Ok(None),
                    Err(e) => return Err(e.into()),
                };

                let all_entries = PointEntry::query()
                    .filter(PointEntry::member_id.eq(member.id))
                    .get()
                    .await?;

                let mut current_balance = 0i64;

                for e in &all_entries {
                    current_balance = current_balance.checked_add(e.delta).ok_or(MarkisaError::Overflow)?;
                }

                if current_balance <= 0 {
                    return Ok(None);
                }

                let amount_to_expire = earn_entry.delta.min(current_balance);

                if amount_to_expire <= 0 {
                    return Ok(None);
                }

                create!(PointEntry {
                    member_id: member.id,
                    delta: -amount_to_expire,
                    kind: PointKind::Expire,
                    reason: "expired".to_owned(),
                    reference: Some(ref_key),
                    order_key: None,
                    expires_at: None,
                    idempotency_key: None,
                    ..
                })
                .await?;

                let new_balance = current_balance
                    .checked_sub(amount_to_expire)
                    .ok_or(MarkisaError::Overflow)?;

                update!(member {
                    points_balance: new_balance
                })
                .await?;

                Ok(Some(member.id))
            })
            .await;

            if let Some(member_id) = crate::error::unpack(outcome)? {
                expired_count += 1;
                MemberExpired { member_id }.dispatch().await?;
            }
        }

        Ok(expired_count)
    }
}
