use laravel::time::Timestamp;

/// The values needed to award points.
#[derive(Clone, Debug)]
pub struct EarnPoints {
    /// The member.
    pub member_id: i64,
    /// The points to award; must be positive.
    pub points: i64,
    /// Why the points were awarded.
    pub reason: String,
    /// An external reference.
    pub reference: Option<String>,
    /// The order that caused the award.
    pub order_key: Option<String>,
    /// When the points expire.
    pub expires_at: Option<Timestamp>,
    /// A caller-supplied key that makes the write idempotent.
    pub idempotency_key: Option<String>,
}

impl EarnPoints {
    /// An award of `points` for `reason`.
    pub fn new(member_id: i64, points: i64, reason: impl Into<String>) -> Self {
        Self {
            member_id,
            points,
            reason: reason.into(),
            reference: None,
            order_key: None,
            expires_at: None,
            idempotency_key: None,
        }
    }

    /// Attach an external reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    /// Attach the order that caused the award.
    pub fn order_key(mut self, order_key: impl Into<String>) -> Self {
        self.order_key = Some(order_key.into());
        self
    }

    /// Set when the points expire.
    pub fn expires_at(mut self, at: Timestamp) -> Self {
        self.expires_at = Some(at);
        self
    }

    /// Set the idempotency key.
    pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}
