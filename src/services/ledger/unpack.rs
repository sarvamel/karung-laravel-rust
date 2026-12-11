use super::prelude::*;

pub(crate) fn unpack<T>(outcome: laravel::Result<T>) -> LedgerResult<T> {
    outcome.map_err(|error| match error.downcast_ref::<LedgerError>() {
        Some(error) => error.clone(),
        None => LedgerError::Database(error),
    })
}
