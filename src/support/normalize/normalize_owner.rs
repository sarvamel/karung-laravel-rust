use crate::error::{LedgerError, LedgerResult};

/// Trim an opaque claim owner and reject an empty one.
pub(crate) fn normalize_owner(owner: &str) -> LedgerResult<String> {
    let owner = owner.trim();

    if owner.is_empty() || owner.len() > 255 {
        return Err(LedgerError::InvalidOwner);
    }

    Ok(owner.to_owned())
}
