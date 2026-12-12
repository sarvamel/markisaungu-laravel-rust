use crate::error::MarkisaResult;
use crate::models::{Member, PointEntry, Tier};

use super::Loyalty;

impl Loyalty {
    /// Finds a member by ID.
    pub async fn find_member(&self, member_id: i64) -> MarkisaResult<Option<Member>> {
        Ok(Member::query().filter(Member::id.eq(member_id)).first().await?)
    }

    /// Finds a member by membership code.
    pub async fn find_member_by_code(&self, code: &str) -> MarkisaResult<Option<Member>> {
        let code = code.trim();
        if code.is_empty() {
            return Ok(None);
        }

        Ok(Member::query().filter(Member::code.eq(code)).first().await?)
    }

    /// Finds a member by contact ID.
    pub async fn find_member_by_contact(&self, contact_id: i64) -> MarkisaResult<Option<Member>> {
        Ok(Member::query()
            .filter(Member::contact_id.eq(contact_id))
            .first()
            .await?)
    }

    /// Lists point entries for a member in write order.
    pub async fn point_entries(&self, member_id: i64) -> MarkisaResult<Vec<PointEntry>> {
        Ok(PointEntry::query()
            .filter(PointEntry::member_id.eq(member_id))
            .order_by(PointEntry::id)
            .get()
            .await?)
    }

    /// Finds a tier by ID.
    pub async fn find_tier(&self, tier_id: i64) -> MarkisaResult<Option<Tier>> {
        Ok(Tier::query().filter(Tier::id.eq(tier_id)).first().await?)
    }

    /// Lists active tier levels ordered by threshold points.
    pub async fn active_tiers(&self) -> MarkisaResult<Vec<Tier>> {
        Ok(Tier::query()
            .filter(Tier::active.eq(true))
            .order_by(Tier::threshold_points.desc())
            .get()
            .await?)
    }
}
