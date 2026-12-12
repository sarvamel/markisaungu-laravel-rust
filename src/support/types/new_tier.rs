use serde_json::Value;

/// The values needed to create a membership tier.
#[derive(Clone, Debug)]
pub struct NewTier {
    /// The display name.
    pub name: String,
    /// The lifetime earn total needed to reach the tier.
    pub threshold_points: i64,
    /// The earn rate in basis points.
    pub earn_bps: i64,
    /// Free-form benefits stored as JSON.
    pub benefits: Value,
}

impl NewTier {
    /// An active tier with a default earn rate of 100 basis points.
    pub fn new(name: impl Into<String>, threshold_points: i64) -> Self {
        Self {
            name: name.into(),
            threshold_points,
            earn_bps: 100,
            benefits: Value::Object(serde_json::Map::new()),
        }
    }

    /// Set the earn rate in basis points.
    pub fn earn_bps(mut self, earn_bps: i64) -> Self {
        self.earn_bps = earn_bps;
        self
    }

    /// Attach JSON benefits.
    pub fn benefits(mut self, benefits: Value) -> Self {
        self.benefits = benefits;
        self
    }
}
