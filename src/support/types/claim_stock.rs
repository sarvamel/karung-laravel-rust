use laravel::time::Timestamp;

/// A capacity hold on one item at one location.
#[derive(Clone, Debug)]
pub struct ClaimStock {
    /// The opaque item key.
    pub item: String,
    /// The opaque location key.
    pub location: String,
    /// The number of units to hold.
    pub quantity: i64,
    /// The first moment the hold applies.
    pub starts_at: Timestamp,
    /// The moment the hold stops applying.
    pub ends_at: Timestamp,
    /// The opaque owner key.
    pub owner: String,
    /// An external reference.
    pub reference: Option<String>,
    /// A key that makes a retried claim idempotent.
    pub idempotency_key: Option<String>,
}

impl ClaimStock {
    /// A hold of `quantity` units on `[starts_at, ends_at)`.
    pub fn new(
        item: impl Into<String>,
        location: impl Into<String>,
        quantity: i64,
        starts_at: Timestamp,
        ends_at: Timestamp,
        owner: impl Into<String>,
    ) -> Self {
        Self {
            item: item.into(),
            location: location.into(),
            quantity,
            starts_at,
            ends_at,
            owner: owner.into(),
            reference: None,
            idempotency_key: None,
        }
    }

    /// Attach an external reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    /// Attach an idempotency key.
    pub fn idempotency_key(mut self, key: impl Into<String>) -> Self {
        self.idempotency_key = Some(key.into());
        self
    }
}
