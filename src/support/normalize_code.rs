use crate::error::{MarkisaError, MarkisaResult};

const MAX_CODE_BYTES: usize = 64;

pub(crate) fn normalize_code(value: &str) -> MarkisaResult<String> {
    let code = value.trim();

    if code.is_empty() || code.len() > MAX_CODE_BYTES || code.chars().any(char::is_whitespace) {
        return Err(MarkisaError::InvalidValue {
            value: value.to_owned(),
        });
    }

    Ok(code.to_owned())
}
