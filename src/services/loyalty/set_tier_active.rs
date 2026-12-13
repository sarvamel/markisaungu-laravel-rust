use laravel::model::update;

use crate::error::{MarkisaError, MarkisaResult};
use crate::models::Tier;

use super::Loyalty;

impl Loyalty {
    /// Activates or deactivates a tier.
    ///
    /// A deactivated tier stays in the table and keeps its history but is no
    /// longer assigned by [`Loyalty::evaluate_tier`].
    pub async fn set_tier_active(&self, tier_id: i64, active: bool) -> MarkisaResult<Tier> {
        let mut tier = Tier::query()
            .filter(Tier::id.eq(tier_id))
            .first()
            .await?
            .ok_or(MarkisaError::TierNotFound(tier_id))?;

        update!(tier { active: active }).await?;

        Ok(tier)
    }
}
