use super::prelude::*;

impl Ledger {
    /// The claim with this ID, or `None` when it does not exist.
    pub async fn get_claim(&self, claim_id: i64) -> LedgerResult<Option<Claim>> {
        Ok(Claim::query().filter(Claim::id.eq(claim_id)).first().await?)
    }
}
