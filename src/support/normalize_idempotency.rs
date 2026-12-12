use crate::error::{MarkisaError, MarkisaResult};

const MAX_KEY_BYTES: usize = 191;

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
