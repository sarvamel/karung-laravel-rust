use crate::error::{LedgerError, LedgerResult};

/// Trim a reference and turn an empty one into `None`.
pub(crate) fn normalize_reference(reference: Option<&str>) -> LedgerResult<Option<String>> {
    match reference.map(str::trim).filter(|reference| !reference.is_empty()) {
        Some(reference) if reference.len() > 255 => Err(LedgerError::InvalidReference),
        Some(reference) => Ok(Some(reference.to_owned())),
        None => Ok(None),
    }
}
