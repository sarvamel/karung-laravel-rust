/// A move of stock between two locations of one item.
#[derive(Clone, Debug)]
pub struct TransferStock {
    /// The opaque item key.
    pub item: String,
    /// The location the stock leaves.
    pub from: String,
    /// The location the stock arrives at.
    pub to: String,
    /// The number of units to move.
    pub quantity: i64,
    /// The wrapper-defined movement kind for both rows.
    pub kind: String,
    /// An external reference.
    pub reference: Option<String>,
    /// A key that makes a retried transfer idempotent.
    pub idempotency_key: Option<String>,
}

impl TransferStock {
    /// A move of `quantity` units, recorded as `transfer`.
    pub fn new(item: impl Into<String>, from: impl Into<String>, to: impl Into<String>, quantity: i64) -> Self {
        Self {
            item: item.into(),
            from: from.into(),
            to: to.into(),
            quantity,
            kind: String::from("transfer"),
            reference: None,
            idempotency_key: None,
        }
    }

    /// Override the movement kind written for both rows.
    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = kind.into();
        self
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
