use crate::error::{MarkisaError, MarkisaResult};

pub(crate) fn positive(points: i64) -> MarkisaResult<i64> {
    if points <= 0 {
        return Err(MarkisaError::InvalidPoints(points));
    }

    Ok(points)
}
