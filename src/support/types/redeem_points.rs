/// The values needed to spend points.
#[derive(Clone, Debug)]
pub struct RedeemPoints {
    /// The member.
    pub member_id: i64,
    /// The points to spend; must be positive.
    pub points: i64,
    /// Why the points were spent.
    pub reason: String,
    /// An external reference.
    pub reference: Option<String>,
    /// The order that caused the spend.
    pub order_key: Option<String>,
    /// A caller-supplied key that makes the write idempotent.
    pub idempotency_key: Option<String>,
}

impl RedeemPoints {
    /// A redemption of `points` for `reason`.
    pub fn new(member_id: i64, points: i64, reason: impl Into<String>) -> Self {
        Self {
            member_id,
            points,
            reason: reason.into(),
            reference: None,
            order_key: None,
            idempotency_key: None,
        }
    }

    /// Attach an external reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    /// Attach the order that caused the spend.
    pub fn order_key(mut self, order_key: impl Into<String>) -> Self {
        self.order_key = Some(order_key.into());
        self
    }

    /// Set the idempotency key.
    pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}
