use super::prelude::*;

impl Ledger {
    /// Apply a signed change to one balance and record one movement.
    ///
    /// A negative delta may not take units that an active claim holds. Retrying
    /// with the same idempotency key returns the current balance and the
    /// movement written by the first call.
    pub async fn apply(&self, change: ApplyStock) -> LedgerResult<ApplyResult> {
        let item = normalize_item(&change.item)?;
        let location = normalize_location(&change.location)?;
        let kind = normalize_kind(&change.kind)?;
        let reference = normalize_reference(change.reference.as_deref())?;
        let key = normalize_idempotency_key(change.idempotency_key.as_deref())?;
        let delta = change.delta;

        if delta == 0 {
            return Err(LedgerError::InvalidQuantity(delta));
        }

        let outcome = db::transaction(async |_| -> laravel::Result<ApplyResult> {
            let mut balance = locked_balance(&item, &location).await?;

            if let Some(key) = key.as_deref() {
                let existing = Movement::query()
                    .filter(Movement::idempotency_key.eq(key))
                    .lock_for_update()
                    .first()
                    .await?;

                if let Some(existing) = existing {
                    if existing.item != item
                        || existing.location != location
                        || existing.quantity != delta
                        || existing.kind != kind
                        || existing.reference != reference
                        || existing.claim_id.is_some()
                        || existing.pair_id.is_some()
                    {
                        return Err(LedgerError::KeyConflict(key.to_owned()).into());
                    }

                    return Ok(ApplyResult {
                        balance,
                        movement: existing,
                    });
                }
            }

            if delta < 0 {
                let requested = delta.checked_neg().ok_or(LedgerError::QuantityOverflow)?;
                let claims = active_claims(&item, &location, now().timestamp()).await?;
                let available = (balance.quantity - sum_open(&claims)).max(0);

                if available < requested {
                    return Err(
                        LedgerError::InsufficientBalance(item.clone(), location.clone(), requested, available).into(),
                    );
                }

                let quantity = balance
                    .quantity
                    .checked_sub(requested)
                    .ok_or(LedgerError::QuantityOverflow)?;
                update!(balance { quantity: quantity }).await?;
            } else {
                let quantity = balance
                    .quantity
                    .checked_add(delta)
                    .ok_or(LedgerError::QuantityOverflow)?;
                update!(balance { quantity: quantity }).await?;
            }

            let movement = if let Some(key) = key.as_deref() {
                match Movement::first_or_create(
                    Movement::idempotency_key.eq(key),
                    create!(Movement {
                        item: item.clone(),
                        location: location.clone(),
                        quantity: delta,
                        kind: kind.clone(),
                        reference: reference.clone(),
                        claim_id: None,
                        ..
                    }),
                )
                .found_or_created()
                .await?
                {
                    FoundOrCreated::Created(movement) => movement,
                    FoundOrCreated::Found(_) => {
                        return Err(LedgerError::KeyConflict(key.to_owned()).into());
                    }
                }
            } else {
                create!(Movement {
                    item,
                    location,
                    quantity: delta,
                    kind,
                    reference,
                    claim_id: None,
                })
                .await?
            };

            Ok(ApplyResult { balance, movement })
        })
        .await;

        unpack(outcome)
    }
}
