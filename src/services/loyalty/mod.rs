//! Loyalty members, tiers, and point entries.

mod adjust;
mod balance;
mod deactivate_member;
mod earn;
mod enroll;
mod evaluate_tier;
mod expire;
mod find;
mod integration;
mod redeem;
mod set_tier_active;
mod tiers;

use salakbali_laravel::{Contact, ContactId, ContactKind, Contacts};

use crate::error::{MarkisaError, MarkisaResult};
use crate::models::Member;

/// Manages loyalty enrollment, earning, redemption, and tier levels.
#[derive(Clone, Copy, Debug, Default)]
pub struct Loyalty;

impl Loyalty {
    /// A loyalty service with no state.
    pub fn new() -> Self {
        Self
    }
}

pub(crate) async fn customer(contact_id: i64) -> MarkisaResult<Contact> {
    let contact = Contacts::new()
        .find_by_id(ContactId::new(contact_id))
        .await
        .map_err(|error| MarkisaError::Database(error.into()))?
        .ok_or(MarkisaError::ContactNotFound(contact_id))?;

    if contact.kind != ContactKind::Customer {
        return Err(MarkisaError::NotCustomer(contact.id));
    }

    Ok(contact)
}

pub(crate) async fn member(member_id: i64) -> MarkisaResult<Member> {
    Member::query()
        .filter(Member::id.eq(member_id))
        .first()
        .await?
        .ok_or(MarkisaError::MemberNotFound(member_id))
}

pub(crate) async fn active_member(member_id: i64) -> MarkisaResult<Member> {
    let member = member(member_id).await?;

    if !member.active {
        return Err(MarkisaError::MemberInactive(member.id));
    }

    Ok(member)
}

pub(crate) async fn lock_member(member_id: i64) -> MarkisaResult<Member> {
    let member = Member::query()
        .filter(Member::id.eq(member_id))
        .lock_for_update()
        .first()
        .await?
        .ok_or(MarkisaError::MemberNotFound(member_id))?;

    if !member.active {
        return Err(MarkisaError::MemberInactive(member.id));
    }

    Ok(member)
}
