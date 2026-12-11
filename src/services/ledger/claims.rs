use super::prelude::*;

impl Ledger {
    /// The claims that match a query, newest first.
    ///
    /// Pass `ClaimQuery::before(id)` to page. The limit is clamped to 1–100.
    pub async fn claims(&self, query: ClaimQuery) -> LedgerResult<Vec<Claim>> {
        let ClaimQuery {
            item,
            location,
            status,
            owner,
            overlap,
            before_id,
            limit,
        } = query;

        let overlap = overlap.map(|(start, end)| (normalize_timestamp(start), normalize_timestamp(end)));

        if let Some((start, end)) = overlap
            && start >= end
        {
            return Err(LedgerError::InvalidInterval);
        }

        let mut builder = Claim::query();

        if let Some(item) = item {
            builder = builder.filter(Claim::item.eq(normalize_item(&item)?));
        }

        if let Some(location) = location {
            builder = builder.filter(Claim::location.eq(normalize_location(&location)?));
        }

        if let Some(status) = status {
            builder = builder.filter(Claim::status.eq(status));
        }

        if let Some(owner) = owner {
            builder = builder.filter(Claim::owner.eq(normalize_owner(&owner)?));
        }

        if let Some((start, end)) = overlap {
            builder = builder
                .filter(Claim::starts_at.lt(end))
                .filter(Claim::ends_at.gt(start));
        }

        if let Some(before) = before_id {
            if before <= 0 {
                return Err(LedgerError::InvalidCursor(before));
            }

            builder = builder.filter(Claim::id.lt(before));
        }

        Ok(builder
            .order_by(Claim::id.desc())
            .limit(limit.clamp(1, 100))
            .get()
            .await?)
    }
}
