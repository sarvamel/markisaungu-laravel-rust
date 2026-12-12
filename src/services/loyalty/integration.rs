use crate::error::MarkisaResult;
use crate::integration::{HasMember, MemberId};
use crate::models::Member;

use super::Loyalty;

impl Loyalty {
    /// Finds a member by typed ID.
    pub async fn find_member_by_id(&self, id: MemberId) -> MarkisaResult<Option<Member>> {
        self.find_member(id.get()).await
    }

    /// Looks up the member a consumer model refers to.
    pub async fn member_for(&self, owner: &impl HasMember) -> MarkisaResult<Option<Member>> {
        match owner.member_id() {
            Some(id) => self.find_member_by_id(id).await,
            None => Ok(None),
        }
    }

    /// Loads several members in one query.
    pub async fn members_by_ids(&self, ids: &[MemberId]) -> MarkisaResult<Vec<Member>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(Member::query()
            .filter(Member::id.is_in(raw))
            .order_by(Member::id)
            .get()
            .await?)
    }
}
