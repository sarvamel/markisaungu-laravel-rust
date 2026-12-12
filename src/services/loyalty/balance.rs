use crate::error::{MarkisaError, MarkisaResult};
use crate::models::PointEntry;

use super::{Loyalty, active_member};

impl Loyalty {
    /// Returns a member's current point balance computed from all point entries.
    pub async fn balance(&self, member_id: i64) -> MarkisaResult<i64> {
        let member = active_member(member_id).await?;

        let entries = PointEntry::query()
            .filter(PointEntry::member_id.eq(member.id))
            .get()
            .await?;

        let mut balance = 0i64;

        for entry in &entries {
            balance = balance.checked_add(entry.delta).ok_or(MarkisaError::Overflow)?;
        }

        Ok(balance)
    }
}
