/// A request to turn part of a claim into a movement.
#[derive(Clone, Debug)]
pub struct ConsumeClaim {
    /// The claim to consume.
    pub claim_id: i64,
    /// The number of units to consume.
    pub quantity: i64,
    /// The wrapper-defined movement kind.
    pub kind: String,
    /// An external reference.
    pub reference: Option<String>,
    /// A key that makes a retried consume idempotent.
    pub idempotency_key: Option<String>,
}

impl ConsumeClaim {
    /// Consume `quantity` units of a claim, recorded as `consume`.
    pub fn new(claim_id: i64, quantity: i64) -> Self {
        Self {
            claim_id,
            quantity,
            kind: String::from("consume"),
            reference: None,
            idempotency_key: None,
        }
    }

    /// Override the movement kind.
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
