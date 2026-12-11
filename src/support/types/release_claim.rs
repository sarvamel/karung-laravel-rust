/// A request to free capacity held by a claim.
///
/// `released_total` is the cumulative number of units released from the claim,
/// not the additional amount. A retry with the same total does nothing, so the
/// call is idempotent without a key. Leave it unset to release every open unit.
#[derive(Clone, Debug)]
pub struct ReleaseClaim {
    /// The claim to release.
    pub claim_id: i64,
    /// The cumulative total of released units, or `None` for every open unit.
    pub released_total: Option<i64>,
}

impl ReleaseClaim {
    /// Release every open unit of the claim.
    pub fn new(claim_id: i64) -> Self {
        Self {
            claim_id,
            released_total: None,
        }
    }

    /// Release up to a cumulative total of `total` units.
    pub fn released_total(mut self, total: i64) -> Self {
        self.released_total = Some(total);
        self
    }
}

impl From<i64> for ReleaseClaim {
    fn from(claim_id: i64) -> Self {
        Self::new(claim_id)
    }
}
