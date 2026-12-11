use crate::error::{LedgerError, LedgerResult};

/// Trim a wrapper-defined movement kind and reject an empty one.
pub(crate) fn normalize_kind(kind: &str) -> LedgerResult<String> {
    let kind = kind.trim();

    if kind.is_empty() || kind.len() > 64 {
        return Err(LedgerError::InvalidKind);
    }

    Ok(kind.to_owned())
}
