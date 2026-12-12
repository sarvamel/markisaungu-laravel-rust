use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// A membership level.
#[model(table = "markisaungu_tiers")]
pub struct Tier {
    /// The primary key.
    pub id: i64,
    /// The display name.
    pub name: String,
    /// The lifetime earn total needed to reach the tier.
    pub threshold_points: i64,
    /// The earn rate in basis points, kept for future pricing use.
    #[default]
    pub earn_bps: i64,
    /// Free-form benefits stored as JSON.
    pub benefits: serde_json::Value,
    /// Whether the tier can be assigned.
    #[default]
    pub active: bool,
    /// When the tier was created.
    pub created_at: Timestamp,
    /// When the tier was last updated.
    pub updated_at: Timestamp,
}

/// A customer enrolled in the loyalty program.
#[model(table = "markisaungu_members")]
pub struct Member {
    /// The primary key.
    pub id: i64,
    /// The salakbali contact ID.
    pub contact_id: i64,
    /// The stable membership code.
    pub code: String,
    /// The current tier, when one qualifies.
    pub tier_id: Option<i64>,
    /// The cached points balance.
    #[default]
    pub points_balance: i64,
    /// When the customer joined.
    pub joined_at: Timestamp,
    /// Whether the membership can earn and redeem.
    #[default]
    pub active: bool,
    /// When the member was created.
    pub created_at: Timestamp,
    /// When the member was last updated.
    pub updated_at: Timestamp,
}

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
