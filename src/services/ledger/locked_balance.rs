use super::prelude::*;

/// Find or create a balance and lock its row.
pub(crate) async fn locked_balance(item: &str, location: &str) -> laravel::Result<Balance> {
    let balance = ensure_balance(item, location).await?;

    lock_balance(balance.id)
        .await?
        .ok_or_else(|| LedgerError::BalanceNotFound(item.to_owned(), location.to_owned()).into())
}
