use laravel::model::update;

use crate::error::MarkisaResult;
use crate::models::Member;

use super::{Loyalty, member};

impl Loyalty {
    /// Deactivates a member.
    ///
    /// A deactivated member cannot earn, redeem, or evaluate a tier. The point
    /// history stays unchanged. Deactivating a deactivated member returns it
    /// unchanged.
    pub async fn deactivate_member(&self, member_id: i64) -> MarkisaResult<Member> {
        let mut member = member(member_id).await?;

        if !member.active {
            return Ok(member);
        }

        update!(member { active: false }).await?;

        Ok(member)
    }
}
