use crate::models::{Balance, Movement};

/// The balance after a change, and the movement that recorded it.
#[derive(Clone, Debug)]
pub struct ApplyResult {
    /// The balance after the change.
    pub balance: Balance,
    /// The movement the change wrote, or the existing one on a replay.
    pub movement: Movement,
}
