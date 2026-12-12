use laravel::model::model;
use laravel::time::Timestamp;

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
