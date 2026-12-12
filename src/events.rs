//! Membership events dispatched after the write commits.

use laravel::event::Event;

/// A customer enrolled in the loyalty program.
#[derive(Clone, Debug, Event)]
pub struct MemberEnrolled {
    /// The new member.
    pub member_id: i64,
}

/// Points were expired from a member.
#[derive(Clone, Debug, Event)]
pub struct MemberExpired {
    /// The member whose points expired.
    pub member_id: i64,
}
