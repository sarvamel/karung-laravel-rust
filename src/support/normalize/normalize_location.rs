use crate::error::{LedgerError, LedgerResult};

/// Trim an opaque location key and reject one that cannot identify a balance.
pub(crate) fn normalize_location(location: &str) -> LedgerResult<String> {
    let location = location.trim();

    if location.is_empty() || location.len() > 191 {
        return Err(LedgerError::InvalidLocation);
    }

    Ok(location.to_owned())
}
