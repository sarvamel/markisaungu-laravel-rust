/// A signed operator correction to a member's point balance.
#[derive(Clone, Debug)]
pub struct AdjustPoints {
    /// The member whose balance changes.
    pub member_id: i64,
    /// The signed change: positive adds points, negative removes them.
    pub delta: i64,
    /// Why the balance changed.
    pub reason: String,
    /// An external reference.
    pub reference: Option<String>,
    /// A caller-supplied key that makes the write idempotent.
    pub idempotency_key: Option<String>,
}

impl AdjustPoints {
    /// An adjustment of `delta` points for `reason`.
    pub fn new(member_id: i64, delta: i64, reason: impl Into<String>) -> Self {
        Self {
            member_id,
            delta,
            reason: reason.into(),
            reference: None,
            idempotency_key: None,
        }
    }

    /// Attach an external reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    /// Set the idempotency key.
    pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}
