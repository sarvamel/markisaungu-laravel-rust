use laravel::db::{self, Transaction};
use laravel::model::create;
use laravel::time::Timestamp;

use crate::error::{MarkisaError, MarkisaResult};
use crate::models::{Member, Tier};
use crate::support::normalize_code;

use super::{Loyalty, customer};

impl Loyalty {
    /// Enrolls a customer contact as a loyalty member.
    pub async fn enroll(&self, contact_id: i64, code: &str) -> MarkisaResult<Member> {
        let code = normalize_code(code)?;
        let customer = customer(contact_id).await?;

        if Member::query()
            .filter(Member::contact_id.eq(customer.id))
            .exists()
            .await?
        {
            return Err(MarkisaError::DuplicateContact(customer.id));
        }

        if Member::query().filter(Member::code.eq(code.as_str())).exists().await? {
            return Err(MarkisaError::DuplicateKey { key: code });
        }

        let qualifying_tier = Tier::query()
            .filter(Tier::active.eq(true))
            .filter(Tier::threshold_points.le(0i64))
            .order_by(Tier::threshold_points.desc())
            .first()
            .await?;

        let tier_id = qualifying_tier.map(|tier| tier.id);
        let now: Timestamp = laravel::now().into();

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<Member> {
            let member = create!(Member {
                contact_id: customer.id,
                code,
                tier_id,
                points_balance: 0,
                joined_at: now,
                active: true,
                ..
            })
            .await?;

            Ok(member)
        })
        .await;

        let member = crate::error::unpack(outcome)?;

        crate::events::MemberEnrolled { member_id: member.id }
            .dispatch()
            .await?;

        Ok(member)
    }
}
