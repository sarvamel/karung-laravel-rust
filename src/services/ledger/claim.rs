use super::prelude::*;

impl Ledger {
    /// Hold capacity on `[starts_at, ends_at)` for one owner.
    ///
    /// The new claim may not overlap a time when the open claims already fill
    /// the balance. The balance row is locked, so two claims for the same item
    /// and location cannot pass the check together. Retrying with the same
    /// idempotency key returns the existing claim.
    pub async fn claim(&self, claim: ClaimStock) -> LedgerResult<Claim> {
        let item = normalize_item(&claim.item)?;
        let location = normalize_location(&claim.location)?;
        let owner = normalize_owner(&claim.owner)?;
        let reference = normalize_reference(claim.reference.as_deref())?;
        let key = normalize_idempotency_key(claim.idempotency_key.as_deref())?;
        let quantity = claim.quantity;
        let starts_at = normalize_timestamp(claim.starts_at);
        let ends_at = normalize_timestamp(claim.ends_at);

        if quantity <= 0 {
            return Err(LedgerError::InvalidQuantity(quantity));
        }

        if starts_at >= ends_at {
            return Err(LedgerError::InvalidInterval);
        }

        let outcome = db::transaction(async |_| -> laravel::Result<Claim> {
            let balance = locked_balance(&item, &location).await?;

            if let Some(key) = key.as_deref() {
                let existing = Claim::query()
                    .filter(Claim::idempotency_key.eq(key))
                    .lock_for_update()
                    .first()
                    .await?;

                if let Some(existing) = existing {
                    if existing.item != item
                        || existing.location != location
                        || existing.quantity != quantity
                        || existing.owner != owner
                        || existing.starts_at != starts_at
                        || existing.ends_at != ends_at
                        || existing.reference != reference
                    {
                        return Err(LedgerError::KeyConflict(key.to_owned()).into());
                    }

                    return Ok(existing);
                }
            }

            let claims = overlapping_claims(&item, &location, starts_at, ends_at).await?;
            let available = headroom(balance.quantity, starts_at, ends_at, &claims);

            if available < quantity {
                return Err(
                    LedgerError::InsufficientBalance(item.clone(), location.clone(), quantity, available).into(),
                );
            }

            let created = if let Some(key) = key.as_deref() {
                match Claim::first_or_create(
                    Claim::idempotency_key.eq(key),
                    create!(Claim {
                        item: item.clone(),
                        location: location.clone(),
                        quantity,
                        consumed: 0,
                        starts_at,
                        ends_at,
                        status: ClaimStatus::Held,
                        owner: owner.clone(),
                        reference: reference.clone(),
                        ..
                    }),
                )
                .found_or_created()
                .await?
                {
                    FoundOrCreated::Found(_) => {
                        return Err(LedgerError::KeyConflict(key.to_owned()).into());
                    }
                    FoundOrCreated::Created(claim) => claim,
                }
            } else {
                create!(Claim {
                    item,
                    location,
                    quantity,
                    consumed: 0,
                    starts_at,
                    ends_at,
                    status: ClaimStatus::Held,
                    owner,
                    reference,
                })
                .await?
            };

            Ok(created)
        })
        .await;

        unpack(outcome)
    }
}
