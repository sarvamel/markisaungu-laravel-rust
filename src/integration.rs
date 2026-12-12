//! The consumer integration surface for memberships.

use laravel::db::schema::Blueprint;

/// The table that stores memberships.
pub const MEMBER_TABLE: &str = "markisaungu_members";

/// The reference column a consumer adds for a member.
pub const MEMBER_COLUMN: &str = "member_id";

/// A typed membership identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MemberId(i64);

impl MemberId {
    /// Wraps a stored member ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<MemberId> for i64 {
    fn from(id: MemberId) -> Self {
        id.get()
    }
}

impl From<i64> for MemberId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A consumer model that refers to a membership.
pub trait HasMember {
    /// The member the model refers to, when one is set.
    fn member_id(&self) -> Option<MemberId>;
}

/// Adds the indexed nullable member column to a consumer table.
pub fn member_column(table: &mut Blueprint) {
    table.big_integer(MEMBER_COLUMN).nullable();
    table.index([MEMBER_COLUMN]);
}
