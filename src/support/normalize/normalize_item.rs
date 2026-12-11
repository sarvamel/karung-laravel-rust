use crate::error::{LedgerError, LedgerResult};

/// Trim an opaque item key and reject one that cannot identify a balance.
pub(crate) fn normalize_item(item: &str) -> LedgerResult<String> {
    let item = item.trim();

    if item.is_empty() || item.len() > 191 {
        return Err(LedgerError::InvalidItem);
    }

    Ok(item.to_owned())
}
