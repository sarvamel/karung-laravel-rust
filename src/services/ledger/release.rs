use super::prelude::*;

impl Ledger {
    /// Free capacity held by a claim.
    ///
    /// `ReleaseClaim::new(id)` releases every open unit. `released_total(n)`
    /// sets the cumulative total released, so a retry with the same total does
    /// nothing. Release writes no movement.
    ///
    /// A total at or below what the claim already released returns the claim
    /// unchanged, so a retry is safe. A total above `quantity - consumed`
    /// returns `ClaimOverReleased`.
    ///
    /// A bare claim ID releases every open unit, so `ledger.release(claim.id)`
    /// stays concise.
    pub async fn release(&self, release: impl Into<ReleaseClaim>) -> LedgerResult<Claim> {
        let release = release.into();
        let claim_id = release.claim_id;
        let requested = release.released_total;

        if claim_id <= 0 {
            return Err(LedgerError::ClaimNotFound(claim_id));
        }

        if let Some(total) = requested
            && total < 0
        {
            return Err(LedgerError::InvalidQuantity(total));
        }

        let outcome = db::transaction(async |_| -> laravel::Result<Claim> {
            let mut claim = locked_claim(claim_id).await?;
            let releasable = claim.quantity - claim.consumed;
            let target = requested.unwrap_or(releasable);

            if target > releasable {
                return Err(LedgerError::ClaimOverReleased(claim_id, target, releasable).into());
            }

            if target <= claim.released {
                return Ok(claim);
            }

            let status = if claim.quantity - claim.consumed - target == 0 {
                ClaimStatus::Released
            } else {
                ClaimStatus::Held
            };

            update!(claim {
                released: target,
                status: status
            })
            .await?;

            Ok(claim)
        })
        .await;

        unpack(outcome)
    }
}
