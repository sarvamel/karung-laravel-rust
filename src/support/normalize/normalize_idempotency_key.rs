use crate::error::{LedgerError, LedgerResult};

/// Trim an idempotency key and turn an empty one into `None`.
pub(crate) fn normalize_idempotency_key(key: Option<&str>) -> LedgerResult<Option<String>> {
    match key.map(str::trim).filter(|key| !key.is_empty()) {
        Some(key) if key.len() > 191 => Err(LedgerError::InvalidKey),
        Some(key) => Ok(Some(key.to_owned())),
        None => Ok(None),
    }
}
