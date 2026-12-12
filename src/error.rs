/// A `Result` whose error is [`MarkisaError`].
pub type MarkisaResult<T> = Result<T, MarkisaError>;

/// Why a loyalty operation did not succeed.
#[derive(Clone, Debug, thiserror::Error)]
pub enum MarkisaError {
    /// A key, code, or reason was empty or longer than its limit.
    #[error("invalid value `{value}`")]
    InvalidValue {
        /// The rejected value.
        value: String,
    },
    /// A point amount was zero or negative.
    #[error("invalid points {0}")]
    InvalidPoints(i64),
    /// A basis-point rate was outside `0..=10000`.
    #[error("invalid rate {0} basis points")]
    InvalidRate(i64),
    /// A points total or balance would overflow.
    #[error("points overflow")]
    Overflow,
    /// No contact has this ID.
    #[error("contact {0} does not exist")]
    ContactNotFound(i64),
    /// The contact is not a customer.
    #[error("contact {0} is not a customer")]
    NotCustomer(i64),
    /// No member has this ID.
    #[error("member {0} does not exist")]
    MemberNotFound(i64),
    /// The member is not active.
    #[error("member {0} is not active")]
    MemberInactive(i64),
    /// No tier has this ID.
    #[error("tier {0} does not exist")]
    TierNotFound(i64),
    /// No active tier qualifies for the member's lifetime points.
    #[error("member {0} has no qualifying tier")]
    NoTier(i64),
    /// The key already belongs to another row.
    #[error("key `{key}` already exists")]
    DuplicateKey {
        /// The duplicate key.
        key: String,
    },
    /// The contact is already enrolled.
    #[error("contact {0} already has a membership")]
    DuplicateContact(i64),
    /// A redemption exceeds the member's balance.
    #[error("member {member} has {balance} points but {requested} were requested")]
    InsufficientPoints {
        /// The member ID.
        member: i64,
        /// The current balance.
        balance: i64,
        /// The requested points.
        requested: i64,
    },
    /// The framework failed.
    #[error("the loyalty store failed: {0}")]
    Database(laravel::Error),
}

impl From<laravel::Error> for MarkisaError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}

pub(crate) fn unpack<T>(outcome: laravel::Result<T>) -> MarkisaResult<T> {
    outcome.map_err(|error| {
        if let Some(error) = error.downcast_ref::<MarkisaError>() {
            return error.clone();
        }
        MarkisaError::Database(error)
    })
}
