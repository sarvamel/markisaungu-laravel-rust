use laravel::time::Timestamp;
use serde_json::Value;

use crate::error::{MarkisaError, MarkisaResult};

const MAX_CODE_BYTES: usize = 64;
const MAX_TEXT_BYTES: usize = 255;
const MAX_KEY_BYTES: usize = 191;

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

pub(crate) fn normalize_code(value: &str) -> MarkisaResult<String> {
    let code = value.trim();

    if code.is_empty() || code.len() > MAX_CODE_BYTES || code.chars().any(char::is_whitespace) {
        return Err(MarkisaError::InvalidValue {
            value: value.to_owned(),
        });
    }

    Ok(code.to_owned())
}

pub(crate) fn normalize_text(value: &str) -> MarkisaResult<String> {
    let text = value.trim();

    if text.is_empty() || text.len() > MAX_TEXT_BYTES {
        return Err(MarkisaError::InvalidValue {
            value: value.to_owned(),
        });
    }

    Ok(text.to_owned())
}

pub(crate) fn normalize_optional(value: Option<String>) -> MarkisaResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return Ok(None);
    }

    if trimmed.len() > MAX_TEXT_BYTES {
        return Err(MarkisaError::InvalidValue {
            value: trimmed.to_owned(),
        });
    }

    Ok(Some(trimmed.to_owned()))
}

pub(crate) fn normalize_idempotency(value: Option<String>) -> MarkisaResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let key = value.trim();

    if key.is_empty() {
        return Ok(None);
    }

    if key.len() > MAX_KEY_BYTES || key.chars().any(char::is_whitespace) {
        return Err(MarkisaError::InvalidValue { value: key.to_owned() });
    }

    Ok(Some(key.to_owned()))
}

pub(crate) fn positive(points: i64) -> MarkisaResult<i64> {
    if points <= 0 {
        return Err(MarkisaError::InvalidPoints(points));
    }

    Ok(points)
}

pub(crate) fn non_negative(points: i64) -> MarkisaResult<i64> {
    if points < 0 {
        return Err(MarkisaError::InvalidPoints(points));
    }

    Ok(points)
}
