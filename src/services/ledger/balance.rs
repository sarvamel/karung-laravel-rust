use super::prelude::*;

impl Ledger {
    /// The balance for one item at one location, or `None` when it has never
    /// held stock there.
    pub async fn balance(&self, item: &str, location: &str) -> LedgerResult<Option<Balance>> {
        let item = normalize_item(item)?;
        let location = normalize_location(location)?;

        Ok(Balance::query()
            .filter(Balance::item.eq(item.as_str()))
            .filter(Balance::location.eq(location.as_str()))
            .first()
            .await?)
    }
}
