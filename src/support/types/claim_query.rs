use laravel::time::Timestamp;

use crate::models::ClaimStatus;

/// A filter for the claim ledger.
#[derive(Clone, Debug)]
pub struct ClaimQuery {
    /// Keep only claims of this item.
    pub item: Option<String>,
    /// Keep only claims at this location.
    pub location: Option<String>,
    /// Keep only claims in this state.
    pub status: Option<ClaimStatus>,
    /// Keep only claims of this owner.
    pub owner: Option<String>,
    /// Keep only claims that overlap this interval.
    pub overlap: Option<(Timestamp, Timestamp)>,
    /// Keep only claims with an ID below this cursor.
    pub before_id: Option<i64>,
    /// The maximum number of rows, clamped to 1–100.
    pub limit: u64,
}

impl Default for ClaimQuery {
    fn default() -> Self {
        Self {
            item: None,
            location: None,
            status: None,
            owner: None,
            overlap: None,
            before_id: None,
            limit: 50,
        }
    }
}

impl ClaimQuery {
    /// An unfiltered query for the fifty newest claims.
    pub fn new() -> Self {
        Self::default()
    }

    /// Keep only claims of `item`.
    pub fn item(mut self, item: impl Into<String>) -> Self {
        self.item = Some(item.into());
        self
    }

    /// Keep only claims at `location`.
    pub fn location(mut self, location: impl Into<String>) -> Self {
        self.location = Some(location.into());
        self
    }

    /// Keep only claims in `status`.
    pub fn status(mut self, status: ClaimStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Keep only claims of `owner`.
    pub fn owner(mut self, owner: impl Into<String>) -> Self {
        self.owner = Some(owner.into());
        self
    }

    /// Keep only claims that overlap `[start, end)`.
    pub fn overlapping(mut self, start: Timestamp, end: Timestamp) -> Self {
        self.overlap = Some((start, end));
        self
    }

    /// Keep only claims older than this ID.
    pub fn before(mut self, claim_id: i64) -> Self {
        self.before_id = Some(claim_id);
        self
    }

    /// Return at most `limit` rows. The value is clamped to 1–100.
    pub fn limit(mut self, limit: i64) -> Self {
        self.limit = u64::try_from(limit.clamp(1, 100)).unwrap_or(50);
        self
    }
}
