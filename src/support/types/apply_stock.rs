/// A signed change to one balance.
#[derive(Clone, Debug)]
pub struct ApplyStock {
    /// The opaque item key.
    pub item: String,
    /// The opaque location key.
    pub location: String,
    /// The signed change: positive for stock in, negative for stock out.
    pub delta: i64,
    /// The wrapper-defined movement kind.
    pub kind: String,
    /// An external reference.
    pub reference: Option<String>,
    /// A key that makes a retried change idempotent.
    pub idempotency_key: Option<String>,
}

impl ApplyStock {
    /// A change of `delta` units at one location, recorded as `kind`.
    pub fn new(item: impl Into<String>, location: impl Into<String>, delta: i64, kind: impl Into<String>) -> Self {
        Self {
            item: item.into(),
            location: location.into(),
            delta,
            kind: kind.into(),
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
