//! The ledger kernel: balances, movements, and claims.

mod active_claims;
mod apply;
mod available;
mod available_between;
mod balance;
mod claim;
mod claims;
mod consume;
mod ensure_balance;
mod find_movement;
mod get_claim;
mod headroom;
mod lock_balance;
mod locked_balance;
mod locked_claim;
mod locked_pair;
mod movements;
mod overlapping_claims;
mod prelude;
mod release;
mod sum_open;
mod transfer;
mod unpack;

use laravel::container::singleton;

/// A minimal quantity ledger for higher-level inventory packages.
///
/// The ledger knows three records: a balance per opaque item and location, an
/// append-only movement per change, and a claim that holds capacity on a time
/// interval. It does not know what an item, a location, a movement kind, or a
/// claim owner means. A warehouse, rental, or cafe package defines those and
/// maps [`LedgerError`](crate::LedgerError) to its own responses.
#[derive(Clone, Debug, Default)]
pub struct Ledger;

impl Ledger {
    /// Build a ledger handle. It holds no state; the database does.
    pub fn new() -> Self {
        Self
    }
}

#[singleton]
async fn ledger() -> laravel::Result<Ledger> {
    Ok(Ledger)
}
