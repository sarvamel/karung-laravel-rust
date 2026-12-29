use laravel::time::Timestamp;

/// A filter for the movement ledger.
#[derive(Clone, Debug)]
pub struct MovementQuery {
    /// Keep only movements of this item.
    pub item: Option<String>,
    /// Keep only movements at this location.
    pub location: Option<String>,
    /// Keep only movements of this kind.
    pub kind: Option<String>,
    /// Keep only movements at or after this moment.
    pub from: Option<Timestamp>,
    /// Keep only movements before this moment.
    pub to: Option<Timestamp>,
    /// Keep only movements with an ID below this cursor.
    pub before_id: Option<i64>,
    /// The maximum number of rows, clamped to 1–100.
    pub limit: u64,
}

impl Default for MovementQuery {
    fn default() -> Self {
        Self {
            item: None,
            location: None,
            kind: None,
            from: None,
            to: None,
            before_id: None,
            limit: 50,
        }
    }
}

impl MovementQuery {
    /// An unfiltered query for the fifty newest movements.
    pub fn new() -> Self {
        Self::default()
    }

    /// Keep only movements of `item`.
    pub fn item(mut self, item: impl Into<String>) -> Self {
        self.item = Some(item.into());
        self
    }

    /// Keep only movements at `location`.
    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.location = Some(location.into());
        self
    }

    /// Keep only movements of `kind`.
    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = Some(kind.into());
        self
    }

    /// Keep only movements at or after `from`.
    pub fn from(mut self, from: Timestamp) -> Self {
        self.from = Some(from);
        self
    }

    /// Keep only movements before `to`.
    pub fn to(mut self, to: Timestamp) -> Self {
        self.to = Some(to);
        self
    }

    /// Keep only movements in `[from, to)`.
    pub fn between(mut self, from: Timestamp, to: Timestamp) -> Self {
        self.from = Some(from);
        self.to = Some(to);
        self
    }

    /// Keep only movements older than this ID.
    pub fn before(mut self, movement_id: i64) -> Self {
        self.before_id = Some(movement_id);
        self
    }

    /// Return at most `limit` rows. The value is clamped to 1–100.
    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = u64::try_from(limit.clamp(1, 100)).unwrap_or(50);
        self
    }
}
