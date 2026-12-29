use super::prelude::*;

impl Ledger {
    /// Move stock between two locations of one item.
    ///
    /// The source may not give up units that an active claim holds. The two
    /// balances are locked in key order, so opposite transfers cannot deadlock.
    /// Retrying with the same idempotency key returns the current balances and
    /// both movements written by the first call.
    ///
    /// The key is stored on the outgoing movement, so it identifies the source
    /// side of the move. A retry with a different destination cannot be told
    /// apart from the original; use a key that is unique per transfer.
    pub async fn transfer(&self, transfer: TransferStock) -> LedgerResult<TransferResult> {
        let item = normalize_item(&transfer.item)?;
        let from = normalize_location(&transfer.from)?;
        let to = normalize_location(&transfer.to)?;
        let kind = normalize_kind(&transfer.kind)?;
        let reference = normalize_reference(transfer.reference.as_deref())?;
        let key = normalize_idempotency_key(transfer.idempotency_key.as_deref())?;
        let quantity = transfer.quantity;

        if quantity <= 0 {
            return Err(LedgerError::InvalidQuantity(quantity));
        }

        if from == to {
            return Err(LedgerError::SameLocation(from));
        }

        let outcome = db::transaction(async |_| -> laravel::Result<TransferResult> {
            let (mut from_balance, mut to_balance) = locked_pair(&item, &from, &to).await?;

            if let Some(key) = key.as_deref() {
                let existing = Movement::query()
                    .filter(Movement::idempotency_key.eq(key))
                    .lock_for_update()
                    .first()
                    .await?;

                if let Some(existing) = existing {
                    if existing.item != item
                        || existing.location != from
                        || existing.quantity != -quantity
                        || existing.kind != kind
                        || existing.reference != reference
                        || existing.claim_id.is_some()
                        || existing.pair_id.is_none()
                    {
                        return Err(LedgerError::KeyConflict(key.to_owned()).into());
                    }

                    let Some(pair_id) = existing.pair_id else {
                        return Err(LedgerError::KeyConflict(key.to_owned()).into());
                    };
                    let incoming = find_movement(pair_id)
                        .await?
                        .ok_or(LedgerError::MovementNotFound(pair_id))?;

                    return Ok(TransferResult {
                        source: from_balance,
                        destination: to_balance,
                        outgoing: existing,
                        incoming,
                    });
                }
            }

            let claims = active_claims(&item, &from, now().timestamp()).await?;
            let available = (from_balance.quantity - sum_open(&claims)).max(0);

            if available < quantity {
                return Err(LedgerError::InsufficientBalance(item.clone(), from.clone(), quantity, available).into());
            }

            let new_from = from_balance
                .quantity
                .checked_sub(quantity)
                .ok_or(LedgerError::QuantityOverflow)?;
            let new_to = to_balance
                .quantity
                .checked_add(quantity)
                .ok_or(LedgerError::QuantityOverflow)?;

            update!(from_balance { quantity: new_from }).await?;
            update!(to_balance { quantity: new_to }).await?;

            let mut outgoing = if let Some(key) = key.as_deref() {
                match Movement::first_or_create(
                    Movement::idempotency_key.eq(key),
                    create!(Movement {
                        item: item.clone(),
                        location: from.clone(),
                        quantity: -quantity,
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
                    item: item.clone(),
                    location: from.clone(),
                    quantity: -quantity,
                    kind: kind.clone(),
                    reference: reference.clone(),
                    claim_id: None,
                })
                .await?
            };

            let incoming = create!(Movement {
                item,
                location: to,
                quantity,
                kind,
                reference,
                claim_id: None,
                pair_id: Some(outgoing.id),
            })
            .await?;

            update!(outgoing {
                pair_id: Some(incoming.id)
            })
            .await?;

            Ok(TransferResult {
                source: from_balance,
                destination: to_balance,
                outgoing,
                incoming,
            })
        })
        .await;

        unpack(outcome)
    }
}
