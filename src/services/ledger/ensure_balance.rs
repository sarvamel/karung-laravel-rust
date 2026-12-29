use super::prelude::*;

/// Find or create the balance row for one item at one location.
pub(crate) async fn ensure_balance(item: &str, location: &str) -> laravel::Result<Balance> {
    Balance::first_or_create(
        Balance::item.eq(item) & Balance::location.eq(location),
        create!(Balance { quantity: 0, .. }),
    )
    .await
}
