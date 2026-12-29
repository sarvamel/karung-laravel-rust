use crate::models::{Claim, Movement};

/// The claim after a consume, and the movement that recorded it.
#[derive(Clone, Debug)]
pub struct ConsumeResult {
    /// The claim after the consume.
    pub claim: Claim,
    /// The movement the consume wrote, or the existing one on a replay.
    pub movement: Movement,
}
