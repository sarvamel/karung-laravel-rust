use super::prelude::*;

impl Ledger {
    /// The largest quantity a new claim may take anywhere on `[start, end)`.
    ///
    /// The answer is the smallest headroom across the interval, not the sum of
    /// the claims that touch it. Two claims that only meet at a boundary do not
    /// overlap.
    pub async fn available_between(
        &self,
        item: &str,
        location: &str,
        start: Timestamp,
        end: Timestamp,
    ) -> LedgerResult<i64> {
        if start >= end {
            return Err(LedgerError::InvalidInterval);
        }

        let item = normalize_item(item)?;
        let location = normalize_location(location)?;

        let balance = Balance::query()
            .filter(Balance::item.eq(item.as_str()))
            .filter(Balance::location.eq(location.as_str()))
            .first()
            .await?;
        let claims = overlapping_claims(&item, &location, start, end).await?;

        Ok(headroom(
            balance.map_or(0, |balance| balance.quantity),
            start,
            end,
            &claims,
        ))
    }
}
