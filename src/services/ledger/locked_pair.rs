use super::prelude::*;

/// Find or create two balances and lock them in key order, so two transfers in
/// opposite directions cannot deadlock.
pub(crate) async fn locked_pair(item: &str, from: &str, to: &str) -> laravel::Result<(Balance, Balance)> {
    let left = ensure_balance(item, from).await?;
    let right = ensure_balance(item, to).await?;

    let (low, high) = if left.id <= right.id {
        (left.id, right.id)
    } else {
        (right.id, left.id)
    };

    let low = lock_balance(low)
        .await?
        .ok_or_else(|| LedgerError::BalanceNotFound(item.to_owned(), from.to_owned()))?;

    let high = lock_balance(high)
        .await?
        .ok_or_else(|| LedgerError::BalanceNotFound(item.to_owned(), to.to_owned()))?;

    Ok(if low.location == from { (low, high) } else { (high, low) })
}
