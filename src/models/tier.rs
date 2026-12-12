use laravel::model::model;
use laravel::time::Timestamp;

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
