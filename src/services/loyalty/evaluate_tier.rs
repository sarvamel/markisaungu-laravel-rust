use laravel::db::{self, Transaction};
use laravel::model::update;

use crate::error::{MarkisaError, MarkisaResult};
use crate::models::{PointEntry, PointKind, Tier};

use super::{Loyalty, lock_member};

impl Loyalty {
    /// Evaluates and updates a member's tier level based on lifetime earned points.
    pub async fn evaluate_tier(&self, member_id: i64) -> MarkisaResult<Tier> {
        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<Tier> {
            let mut member = lock_member(member_id).await?;

            let entries = PointEntry::query()
                .filter(PointEntry::member_id.eq(member.id))
                .get()
                .await?;

            let mut lifetime_earn = 0i64;

            for entry in &entries {
                if entry.kind == PointKind::Earn && entry.delta > 0 {
                    lifetime_earn = lifetime_earn.checked_add(entry.delta).ok_or(MarkisaError::Overflow)?;
                }
            }

            let qualifying_tier = Tier::query()
                .filter(Tier::active.eq(true))
                .filter(Tier::threshold_points.le(lifetime_earn))
                .order_by(Tier::threshold_points.desc())
                .first()
                .await?
                .ok_or(MarkisaError::NoTier(member.id))?;

            let tier_id = Some(qualifying_tier.id);

            update!(member { tier_id: tier_id }).await?;

            Ok(qualifying_tier)
        })
        .await;

        crate::error::unpack(outcome)
    }
}
