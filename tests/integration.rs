//! Contract test for the consumer integration surface.

mod common;

use laravel::Application;

use markisaungu_laravel::{HasMember, Loyalty, MEMBER_COLUMN, MEMBER_TABLE, MemberId};
use salakbali_laravel::{ContactKind, Contacts, NewContact};

struct ConsumerOrder {
    member_id: Option<i64>,
}

impl HasMember for ConsumerOrder {
    fn member_id(&self) -> Option<MemberId> {
        self.member_id.map(MemberId::new)
    }
}

#[laravel::test(app = common::create)]
async fn resolves_a_member_through_the_consumer_trait(_app: Application) -> laravel::Result<()> {
    let contact = Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Ayu"))
        .await?;
    let member = Loyalty::new().enroll(contact.id, "M-1").await?;

    let order = ConsumerOrder {
        member_id: Some(member.id),
    };

    let stored = Loyalty::new().member_for(&order).await?.expect("member for owner");

    assert_eq!(stored.id, member.id);
    assert_eq!(stored.code, "M-1");

    let by_id = Loyalty::new()
        .find_member_by_id(MemberId::new(member.id))
        .await?
        .expect("member by typed ID");

    assert_eq!(by_id.id, member.id);
    assert_eq!(MEMBER_TABLE, "markisaungu_members");
    assert_eq!(MEMBER_COLUMN, "member_id");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn loads_several_members_by_typed_id(_app: Application) -> laravel::Result<()> {
    let first = Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Ayu"))
        .await?;
    let second = Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Budi"))
        .await?;

    let first = Loyalty::new().enroll(first.id, "M-1").await?;
    let second = Loyalty::new().enroll(second.id, "M-2").await?;

    let members = Loyalty::new()
        .members_by_ids(&[MemberId::new(first.id), MemberId::new(second.id)])
        .await?;

    assert_eq!(members.len(), 2);

    Ok(())
}
