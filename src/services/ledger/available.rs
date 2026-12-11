use super::prelude::*;

impl Ledger {
    /// The units a new claim may take at `at`, or zero when there is no
    /// balance at the location yet.
    pub async fn available(&self, item: &str, location: &str, at: Timestamp) -> LedgerResult<i64> {
        let item = normalize_item(item)?;
        let location = normalize_location(location)?;

        let balance = Balance::query()
            .filter(Balance::item.eq(item.as_str()))
            .filter(Balance::location.eq(location.as_str()))
            .first()
            .await?;
        let claims = active_claims(&item, &location, at).await?;

        Ok((balance.map_or(0, |balance| balance.quantity) - sum_open(&claims)).max(0))
    }
}
