use super::prelude::*;

impl Ledger {
    /// The movements that match a query, newest first.
    ///
    /// Pass `MovementQuery::before(id)` to page: the next call returns rows
    /// older than the ID the previous page ended on. `from` is inclusive and
    /// `to` is exclusive. The limit is clamped to 1–100.
    pub async fn movements(&self, query: MovementQuery) -> LedgerResult<Vec<Movement>> {
        let MovementQuery {
            item,
            location,
            kind,
            from,
            to,
            before_id,
            limit,
        } = query;

        if let (Some(from), Some(to)) = (from, to)
            && from >= to
        {
            return Err(LedgerError::InvalidInterval);
        }

        let mut builder = Movement::query();

        if let Some(item) = item {
            builder = builder.filter(Movement::item.eq(normalize_item(&item)?));
        }

        if let Some(location) = location {
            builder = builder.filter(Movement::location.eq(normalize_location(&location)?));
        }

        if let Some(kind) = kind {
            builder = builder.filter(Movement::kind.eq(normalize_kind(&kind)?));
        }

        if let Some(from) = from {
            builder = builder.filter(Movement::created_at.ge(normalize_timestamp(from)));
        }

        if let Some(to) = to {
            builder = builder.filter(Movement::created_at.lt(normalize_timestamp(to)));
        }

        if let Some(before) = before_id {
            if before <= 0 {
                return Err(LedgerError::InvalidCursor(before));
            }

            builder = builder.filter(Movement::id.lt(before));
        }

        Ok(builder
            .order_by(Movement::id.desc())
            .limit(limit.clamp(1, 100))
            .get()
            .await?)
    }
}
