use crate::error::{MarkisaError, MarkisaResult};

const MAX_TEXT_BYTES: usize = 255;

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
