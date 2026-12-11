use super::prelude::*;

/// Lock one claim row by its key.
pub(crate) async fn locked_claim(id: i64) -> laravel::Result<Claim> {
    Claim::query()
        .filter(Claim::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .ok_or_else(|| LedgerError::ClaimNotFound(id).into())
}
