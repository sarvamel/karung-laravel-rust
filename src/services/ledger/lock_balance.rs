use super::prelude::*;

/// Lock one balance row by its key.
pub(crate) async fn lock_balance(id: i64) -> laravel::Result<Option<Balance>> {
    Balance::query()
        .filter(Balance::id.eq(id))
        .lock_for_update()
        .first()
        .await
}
