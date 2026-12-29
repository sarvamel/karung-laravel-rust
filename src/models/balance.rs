use laravel::model::model;
use laravel::time::Timestamp;

/// How many units of one opaque item sit at one opaque location.
///
/// The balance is the physical quantity. Claims hold part of it without
/// changing it, so availability is always derived from the balance and the
/// active claims.
#[model(table = "karung_balances")]
pub struct Balance {
    /// The primary key.
    pub id: i64,
    /// The opaque item key, such as `sku:TEA-01` or `asset:CAM-001`.
    pub item: String,
    /// The opaque location key, such as `main` or `bin:A-01`.
    pub location: String,
    /// The number of units on hand. It never drops below zero.
    #[default]
    pub quantity: i64,
    /// When the balance was created.
    pub created_at: Timestamp,
    /// When the balance was last updated.
    pub updated_at: Timestamp,
}
