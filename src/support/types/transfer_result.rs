use crate::models::{Balance, Movement};

/// Both balances after a transfer, and the two movements that recorded it.
#[derive(Clone, Debug)]
pub struct TransferResult {
    /// The balance at the source after the move.
    pub source: Balance,
    /// The balance at the destination after the move.
    pub destination: Balance,
    /// The movement that removed stock from the source.
    pub outgoing: Movement,
    /// The movement that added stock to the destination.
    pub incoming: Movement,
}
