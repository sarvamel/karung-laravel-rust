use laravel::model::model;
use laravel::time::Timestamp;

/// One append-only change to a balance.
///
/// `kind` is an opaque string that the wrapper defines, such as `receive`,
/// `issue`, `rent_out`, or `return`. The kernel never interprets it.
#[model(table = "karung_movements")]
pub struct Movement {
    /// The primary key.
    pub id: i64,
    /// The opaque item key.
    pub item: String,
    /// The opaque location key.
    pub location: String,
    /// The signed change: positive for stock in, negative for stock out.
    pub quantity: i64,
    /// The wrapper-defined reason for the change.
    pub kind: String,
    /// An external reference, such as a purchase order or a rental contract.
    pub reference: Option<String>,
    /// The claim that produced the change, when one did.
    pub claim_id: Option<i64>,
    /// The other leg of a transfer, when this movement is one.
    #[default]
    pub pair_id: Option<i64>,
    /// The key that makes a retried change idempotent.
    pub idempotency_key: Option<String>,
    /// When the movement happened.
    pub created_at: Timestamp,
}
