use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// How a point entry changed the balance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PointKind {
    /// Points were earned.
    Earn,
    /// Points were spent.
    Redeem,
    /// Points expired.
    Expire,
    /// Points were adjusted by an operator.
    Adjust,
}

impl PointKind {
    /// The name stored in the `kind` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Earn => "earn",
            Self::Redeem => "redeem",
            Self::Expire => "expire",
            Self::Adjust => "adjust",
        }
    }
}

/// One change to a member's balance.
#[model(table = "markisaungu_point_entries")]
pub struct PointEntry {
    /// The primary key.
    pub id: i64,
    /// The member.
    pub member_id: i64,
    /// The signed amount: positive to earn, negative to spend or expire.
    pub delta: i64,
    /// What changed the balance.
    #[default]
    pub kind: PointKind,
    /// Why the balance changed.
    pub reason: String,
    /// An external reference.
    pub reference: Option<String>,
    /// The order that caused the change, when any.
    pub order_key: Option<String>,
    /// When earned points expire.
    pub expires_at: Option<Timestamp>,
    /// A caller-supplied key that makes the write idempotent.
    pub idempotency_key: Option<String>,
    /// When the entry was written.
    pub created_at: Timestamp,
}
