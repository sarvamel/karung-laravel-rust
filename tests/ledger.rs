//! Integration tests for the ledger kernel, its provider, and its migrations.

mod common;

use laravel::Application;
use laravel::container::{Inject, resolve};
use laravel::time::{Dates, ToSpan};

use karung_laravel::{
    ApplyStock, ClaimQuery, ClaimStatus, ClaimStock, ConsumeClaim, Ledger, LedgerError, MovementQuery, ReleaseClaim,
    TransferStock,
};

const ITEM: &str = "sku:TEA-01";
const MAIN: &str = "main";
const SHOP: &str = "shop";

async fn ledger() -> Inject<Ledger> {
    resolve::<Ledger>().await.unwrap()
}

async fn stocked(ledger: &Ledger, quantity: i64) {
    ledger
        .apply(ApplyStock::new(ITEM, MAIN, quantity, "receive"))
        .await
        .unwrap();
}

#[laravel::test(app = common::create)]
async fn applying_stock_creates_a_balance_and_a_movement(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;

    let applied = ledger
        .apply(ApplyStock::new(" sku:TEA-01 ", " main ", 10, " receive "))
        .await?;

    assert_eq!(applied.balance.item, ITEM);
    assert_eq!(applied.balance.location, MAIN);
    assert_eq!(applied.balance.quantity, 10);
    assert_eq!(applied.movement.item, ITEM);
    assert_eq!(applied.movement.quantity, 10);
    assert_eq!(applied.movement.kind, "receive");

    let stored = ledger.balance(ITEM, MAIN).await?.expect("balance");

    assert_eq!(stored.quantity, 10);

    let movements = ledger.movements(MovementQuery::new()).await?;

    assert_eq!(movements.len(), 1);
    assert_eq!(movements[0].id, applied.movement.id);
    assert_eq!(movements[0].quantity, 10);
    assert_eq!(movements[0].kind, "receive");
    assert!(movements[0].claim_id.is_none());

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_negative_change_cannot_take_more_than_the_balance(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;

    stocked(&ledger, 10).await;

    let applied = ledger.apply(ApplyStock::new(ITEM, MAIN, -4, "issue")).await?;

    let balance = applied.balance;

    assert_eq!(balance.quantity, 6);

    let error = ledger
        .apply(ApplyStock::new(ITEM, MAIN, -7, "issue"))
        .await
        .unwrap_err();

    assert!(matches!(
        error,
        LedgerError::InsufficientBalance(item, location, 7, 6)
            if item == ITEM && location == MAIN
    ));

    assert_eq!(ledger.balance(ITEM, MAIN).await?.unwrap().quantity, 6);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_negative_change_respects_an_active_claim(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let at = laravel::now().timestamp();
    let ends_at = at.plus(1.hours());

    stocked(&ledger, 10).await;

    ledger
        .claim(ClaimStock::new(ITEM, MAIN, 4, at, ends_at, "order:1"))
        .await?;

    let error = ledger
        .apply(ApplyStock::new(ITEM, MAIN, -7, "issue"))
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::InsufficientBalance(_, _, 7, 6)));

    let applied = ledger.apply(ApplyStock::new(ITEM, MAIN, -6, "issue")).await?;

    let balance = applied.balance;

    assert_eq!(balance.quantity, 4);
    assert_eq!(ledger.available(ITEM, MAIN, at).await?, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_zero_change_is_rejected(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;

    let error = ledger
        .apply(ApplyStock::new(ITEM, MAIN, 0, "adjust"))
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::InvalidQuantity(0)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn applying_the_same_key_twice_writes_one_movement(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;

    let first = ledger
        .apply(
            ApplyStock::new(ITEM, MAIN, 5, "receive")
                .reference("PO-1")
                .idempotency_key("apply-1"),
        )
        .await?;
    let second = ledger
        .apply(
            ApplyStock::new(ITEM, MAIN, 5, "receive")
                .reference("PO-1")
                .idempotency_key("apply-1"),
        )
        .await?;

    assert_eq!(first.movement.id, second.movement.id);
    assert_eq!(second.movement.quantity, 5);
    assert_eq!(ledger.movements(MovementQuery::new()).await?.len(), 1);

    let error = ledger
        .apply(ApplyStock::new(ITEM, MAIN, 6, "receive").idempotency_key("apply-1"))
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::KeyConflict(key) if key == "apply-1"));
    assert_eq!(ledger.balance(ITEM, MAIN).await?.unwrap().quantity, 5);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_transfer_moves_stock_and_records_both_sides(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;

    stocked(&ledger, 10).await;
    ledger.apply(ApplyStock::new(ITEM, SHOP, 3, "receive")).await?;

    let moved = ledger
        .transfer(
            TransferStock::new(ITEM, MAIN, SHOP, 4)
                .reference("TR-1")
                .idempotency_key("transfer-1"),
        )
        .await?;

    assert_eq!(moved.source.location, MAIN);
    assert_eq!(moved.source.quantity, 6);
    assert_eq!(moved.destination.location, SHOP);
    assert_eq!(moved.destination.quantity, 7);
    assert_eq!(moved.outgoing.quantity, -4);
    assert_eq!(moved.incoming.quantity, 4);
    assert_eq!(moved.outgoing.pair_id, Some(moved.incoming.id));
    assert_eq!(moved.incoming.pair_id, Some(moved.outgoing.id));
    assert_eq!(ledger.balance(ITEM, MAIN).await?.unwrap().quantity, 6);
    assert_eq!(ledger.balance(ITEM, SHOP).await?.unwrap().quantity, 7);

    let replay = ledger
        .transfer(
            TransferStock::new(ITEM, MAIN, SHOP, 4)
                .reference("TR-1")
                .idempotency_key("transfer-1"),
        )
        .await?;

    assert_eq!(replay.incoming.id, moved.incoming.id);
    assert_eq!(replay.outgoing.id, moved.outgoing.id);
    assert_eq!(replay.destination.quantity, 7);
    assert_eq!(ledger.movements(MovementQuery::new().limit(100)).await?.len(), 4);

    let error = ledger
        .transfer(TransferStock::new(ITEM, MAIN, SHOP, 4).idempotency_key("transfer-1"))
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::KeyConflict(key) if key == "transfer-1"));

    let error = ledger
        .transfer(
            TransferStock::new(ITEM, MAIN, SHOP, 5)
                .reference("TR-1")
                .idempotency_key("transfer-1"),
        )
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::KeyConflict(key) if key == "transfer-1"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_transfer_needs_two_locations_and_enough_stock(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;

    stocked(&ledger, 10).await;

    let error = ledger
        .transfer(TransferStock::new(ITEM, MAIN, MAIN, 1))
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::SameLocation(location) if location == MAIN));

    let error = ledger
        .transfer(TransferStock::new(ITEM, MAIN, SHOP, 50))
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::InsufficientBalance(_, _, 50, 10)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_transfer_respects_a_claim_at_the_source(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let at = laravel::now().timestamp();
    let ends_at = at.plus(1.hours());

    stocked(&ledger, 10).await;
    ledger
        .claim(ClaimStock::new(ITEM, MAIN, 4, at, ends_at, "order:1"))
        .await?;

    let error = ledger
        .transfer(TransferStock::new(ITEM, MAIN, SHOP, 7))
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::InsufficientBalance(_, _, 7, 6)));

    ledger.transfer(TransferStock::new(ITEM, MAIN, SHOP, 6)).await?;

    assert_eq!(ledger.balance(ITEM, MAIN).await?.unwrap().quantity, 4);
    assert_eq!(ledger.balance(ITEM, SHOP).await?.unwrap().quantity, 6);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_claim_holds_capacity_without_changing_the_balance(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let at = laravel::now().timestamp();
    let ends_at = at.plus(1.hours());

    stocked(&ledger, 10).await;

    let claim = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 4, at, ends_at, "order:1"))
        .await?;

    assert_eq!(claim.status, ClaimStatus::Held);
    assert_eq!(claim.open(), 4);
    assert_eq!(ledger.balance(ITEM, MAIN).await?.unwrap().quantity, 10);
    assert_eq!(ledger.available(ITEM, MAIN, at).await?, 6);
    assert_eq!(ledger.available_between(ITEM, MAIN, at, ends_at).await?, 6);

    let error = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 7, at, ends_at, "order:2"))
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::InsufficientBalance(_, _, 7, 6)));

    ledger
        .claim(ClaimStock::new(ITEM, MAIN, 6, at, ends_at, "order:2"))
        .await?;

    assert_eq!(ledger.available(ITEM, MAIN, at).await?, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn claims_that_only_meet_at_a_boundary_do_not_overlap(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let first_start = laravel::now().timestamp();
    let boundary = first_start.plus(1.hours());
    let end = boundary.plus(1.hours());

    stocked(&ledger, 10).await;

    ledger
        .claim(ClaimStock::new(ITEM, MAIN, 10, first_start, boundary, "order:1"))
        .await?;
    ledger
        .claim(ClaimStock::new(ITEM, MAIN, 10, boundary, end, "order:2"))
        .await?;

    assert_eq!(ledger.available_between(ITEM, MAIN, first_start, end).await?, 0);
    assert_eq!(ledger.available(ITEM, MAIN, boundary).await?, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn available_between_uses_the_peak_of_overlapping_claims(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let start = laravel::now().timestamp();
    let boundary = start.plus(1.hours());
    let end = boundary.plus(1.hours());

    stocked(&ledger, 10).await;

    ledger
        .claim(ClaimStock::new(ITEM, MAIN, 4, start, boundary, "order:1"))
        .await?;
    ledger
        .claim(ClaimStock::new(ITEM, MAIN, 4, boundary, end, "order:2"))
        .await?;

    assert_eq!(ledger.available_between(ITEM, MAIN, start, end).await?, 6);

    ledger
        .claim(ClaimStock::new(ITEM, MAIN, 6, start, end, "order:3"))
        .await?;

    assert_eq!(ledger.available(ITEM, MAIN, start).await?, 0);
    assert_eq!(ledger.available(ITEM, MAIN, boundary).await?, 0);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_claim_rejects_an_empty_interval(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let at = laravel::now().timestamp();

    stocked(&ledger, 10).await;

    let error = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 1, at, at, "order:1"))
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::InvalidInterval));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn claiming_the_same_key_twice_returns_one_claim(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let at = laravel::now().timestamp();
    let ends_at = at.plus(1.hours());

    stocked(&ledger, 10).await;

    let first = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 4, at, ends_at, "order:1").idempotency_key("claim-1"))
        .await?;
    let second = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 4, at, ends_at, "order:1").idempotency_key("claim-1"))
        .await?;

    assert_eq!(first.id, second.id);

    let error = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 5, at, ends_at, "order:1").idempotency_key("claim-1"))
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::KeyConflict(key) if key == "claim-1"));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn claims_can_be_read_by_id_and_filtered(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let at = laravel::now().timestamp();
    let later = at.plus(2.hours());
    let ends_at = at.plus(1.hours());

    stocked(&ledger, 10).await;

    let first = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 2, at, ends_at, "order:1"))
        .await?;
    let second = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 3, later, later.plus(1.hours()), "order:2"))
        .await?;

    let found = ledger.get_claim(first.id).await?.expect("claim");

    assert_eq!(found.id, first.id);
    assert_eq!(found.quantity, first.quantity);
    assert_eq!(found.owner, first.owner);
    assert!(ledger.get_claim(i64::MAX).await?.is_none());

    let all = ledger.claims(ClaimQuery::new()).await?;

    assert_eq!(all.len(), 2);
    assert_eq!(all[0].id, second.id);
    assert_eq!(all[1].id, first.id);

    assert_eq!(ledger.claims(ClaimQuery::new().owner("order:1")).await?.len(), 1);
    assert_eq!(
        ledger.claims(ClaimQuery::new().item(ITEM).location(MAIN)).await?.len(),
        2
    );
    assert_eq!(
        ledger.claims(ClaimQuery::new().status(ClaimStatus::Held)).await?.len(),
        2
    );
    assert_eq!(
        ledger.claims(ClaimQuery::new().overlapping(at, ends_at)).await?.len(),
        1
    );

    let page = ledger.claims(ClaimQuery::new().limit(1)).await?;

    assert_eq!(page.len(), 1);
    assert_eq!(ledger.claims(ClaimQuery::new().before(page[0].id)).await?.len(), 1);

    let error = ledger
        .claims(ClaimQuery::new().overlapping(ends_at, at))
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::InvalidInterval));

    let error = ledger.claims(ClaimQuery::new().before(0)).await.unwrap_err();

    assert!(matches!(error, LedgerError::InvalidCursor(0)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_claim_can_be_released_in_parts(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let at = laravel::now().timestamp();
    let ends_at = at.plus(1.hours());

    stocked(&ledger, 10).await;

    let claim = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 4, at, ends_at, "order:1"))
        .await?;

    let partial = ledger.release(ReleaseClaim::new(claim.id).released_total(1)).await?;

    assert_eq!(partial.released, 1);
    assert_eq!(partial.open(), 3);
    assert_eq!(partial.status, ClaimStatus::Held);
    assert_eq!(ledger.available(ITEM, MAIN, at).await?, 7);

    let replay = ledger.release(ReleaseClaim::new(claim.id).released_total(1)).await?;

    assert_eq!(replay.released, 1);
    assert_eq!(ledger.available(ITEM, MAIN, at).await?, 7);

    let more = ledger.release(ReleaseClaim::new(claim.id).released_total(3)).await?;

    assert_eq!(more.released, 3);
    assert_eq!(more.open(), 1);
    assert_eq!(more.status, ClaimStatus::Held);

    let error = ledger
        .release(ReleaseClaim::new(claim.id).released_total(5))
        .await
        .unwrap_err();

    assert!(matches!(
        error,
        LedgerError::ClaimOverReleased(id, 5, 4) if id == claim.id
    ));

    let closed = ledger.release(ReleaseClaim::new(claim.id).released_total(4)).await?;

    assert_eq!(closed.released, 4);
    assert_eq!(closed.open(), 0);
    assert_eq!(closed.status, ClaimStatus::Released);
    assert_eq!(ledger.available(ITEM, MAIN, at).await?, 10);

    let again = ledger.release(claim.id).await?;

    assert_eq!(again.released, 4);
    assert_eq!(again.status, ClaimStatus::Released);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn consuming_a_claim_lowers_the_balance_and_the_hold(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let at = laravel::now().timestamp();
    let ends_at = at.plus(1.hours());

    stocked(&ledger, 10).await;

    let claim = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 4, at, ends_at, "order:1"))
        .await?;

    let after = ledger
        .consume(ConsumeClaim::new(claim.id, 3).idempotency_key("consume-1"))
        .await?;

    assert_eq!(after.claim.consumed, 3);
    assert_eq!(after.claim.open(), 1);
    assert_eq!(after.claim.status, ClaimStatus::Held);
    assert_eq!(after.movement.claim_id, Some(claim.id));
    assert_eq!(after.movement.quantity, -3);
    assert_eq!(ledger.balance(ITEM, MAIN).await?.unwrap().quantity, 7);
    assert_eq!(ledger.available(ITEM, MAIN, at).await?, 6);

    let replay = ledger
        .consume(ConsumeClaim::new(claim.id, 3).idempotency_key("consume-1"))
        .await?;

    assert_eq!(replay.claim.consumed, 3);
    assert_eq!(ledger.movements(MovementQuery::new().limit(100)).await?.len(), 2);

    let closed = ledger.consume(ConsumeClaim::new(claim.id, 1)).await?;

    assert_eq!(closed.claim.consumed, 4);
    assert_eq!(closed.claim.status, ClaimStatus::Consumed);
    assert_eq!(ledger.balance(ITEM, MAIN).await?.unwrap().quantity, 6);
    assert_eq!(ledger.available(ITEM, MAIN, at).await?, 6);

    let error = ledger.consume(ConsumeClaim::new(claim.id, 1)).await.unwrap_err();

    assert!(matches!(error, LedgerError::ClaimClosed(_, "consumed")));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn a_consume_cannot_take_more_than_the_claim_holds(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let at = laravel::now().timestamp();
    let ends_at = at.plus(1.hours());

    stocked(&ledger, 10).await;

    let claim = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 4, at, ends_at, "order:1"))
        .await?;

    let error = ledger.consume(ConsumeClaim::new(claim.id, 5)).await.unwrap_err();

    assert!(matches!(
        error,
        LedgerError::ClaimOverConsumed(id, 5, 4) if id == claim.id
    ));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn releasing_a_claim_frees_its_units_without_a_movement(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let at = laravel::now().timestamp();
    let ends_at = at.plus(1.hours());

    stocked(&ledger, 10).await;

    let claim = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 4, at, ends_at, "order:1"))
        .await?;

    assert_eq!(ledger.available(ITEM, MAIN, at).await?, 6);

    let released = ledger.release(claim.id).await?;

    assert_eq!(released.status, ClaimStatus::Released);
    assert_eq!(ledger.available(ITEM, MAIN, at).await?, 10);
    assert_eq!(ledger.balance(ITEM, MAIN).await?.unwrap().quantity, 10);
    assert_eq!(ledger.movements(MovementQuery::new()).await?.len(), 1);

    let again = ledger.release(claim.id).await?;

    assert_eq!(again.status, ClaimStatus::Released);

    let error = ledger.consume(ConsumeClaim::new(claim.id, 1)).await.unwrap_err();

    assert!(matches!(error, LedgerError::ClaimClosed(_, "released")));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn releasing_a_consumed_claim_leaves_it_consumed(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let at = laravel::now().timestamp();
    let ends_at = at.plus(1.hours());

    stocked(&ledger, 10).await;

    let claim = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 2, at, ends_at, "order:1"))
        .await?;

    ledger.consume(ConsumeClaim::new(claim.id, 2)).await?;

    let released = ledger.release(claim.id).await?;

    assert_eq!(released.status, ClaimStatus::Consumed);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn movements_can_be_filtered_and_paged(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;

    ledger.apply(ApplyStock::new(ITEM, MAIN, 5, "receive")).await?;
    ledger.apply(ApplyStock::new(ITEM, MAIN, -2, "issue")).await?;
    ledger.apply(ApplyStock::new(ITEM, SHOP, 3, "receive")).await?;

    assert_eq!(ledger.movements(MovementQuery::new()).await?.len(), 3);
    assert_eq!(ledger.movements(MovementQuery::new().location(MAIN)).await?.len(), 2);
    assert_eq!(ledger.movements(MovementQuery::new().kind("receive")).await?.len(), 2);
    assert_eq!(
        ledger
            .movements(MovementQuery::new().item(ITEM).location(SHOP))
            .await?
            .len(),
        1
    );

    let first = ledger.movements(MovementQuery::new().limit(2)).await?;

    assert_eq!(first.len(), 2);

    let next = ledger.movements(MovementQuery::new().before(first[1].id)).await?;

    assert_eq!(next.len(), 1);
    assert!(next[0].id < first[1].id);

    let error = ledger.movements(MovementQuery::new().before(0)).await.unwrap_err();

    assert!(matches!(error, LedgerError::InvalidCursor(0)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn movements_can_be_filtered_by_time(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;

    let first = ledger.apply(ApplyStock::new(ITEM, MAIN, 5, "receive")).await?;
    let second = ledger.apply(ApplyStock::new(ITEM, MAIN, -2, "issue")).await?;

    let start = first.movement.created_at;
    let end = second.movement.created_at.plus(1.seconds());

    assert_eq!(ledger.movements(MovementQuery::new().from(start)).await?.len(), 2);
    assert_eq!(ledger.movements(MovementQuery::new().to(end)).await?.len(), 2);
    assert_eq!(
        ledger.movements(MovementQuery::new().between(start, end)).await?.len(),
        2
    );
    assert_eq!(ledger.movements(MovementQuery::new().to(start)).await?.len(), 0);

    let error = ledger
        .movements(MovementQuery::new().between(end, start))
        .await
        .unwrap_err();

    assert!(matches!(error, LedgerError::InvalidInterval));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn invalid_input_is_rejected_before_the_database(_app: Application) -> laravel::Result<()> {
    let ledger = ledger().await;
    let at = laravel::now().timestamp();
    let ends_at = at.plus(1.hours());
    let long_item = "i".repeat(192);
    let long_kind = "k".repeat(65);
    let long_owner = "o".repeat(256);
    let long_reference = "r".repeat(256);
    let long_key = "k".repeat(192);

    let error = ledger.apply(ApplyStock::new("", MAIN, 1, "receive")).await.unwrap_err();
    assert!(matches!(error, LedgerError::InvalidItem));

    let error = ledger
        .apply(ApplyStock::new(long_item, MAIN, 1, "receive"))
        .await
        .unwrap_err();
    assert!(matches!(error, LedgerError::InvalidItem));

    let error = ledger.apply(ApplyStock::new(ITEM, "", 1, "receive")).await.unwrap_err();
    assert!(matches!(error, LedgerError::InvalidLocation));

    let error = ledger.apply(ApplyStock::new(ITEM, MAIN, 1, "")).await.unwrap_err();
    assert!(matches!(error, LedgerError::InvalidKind));

    let error = ledger
        .apply(ApplyStock::new(ITEM, MAIN, 1, long_kind))
        .await
        .unwrap_err();
    assert!(matches!(error, LedgerError::InvalidKind));

    let error = ledger
        .apply(ApplyStock::new(ITEM, MAIN, 1, "receive").reference(long_reference))
        .await
        .unwrap_err();
    assert!(matches!(error, LedgerError::InvalidReference));

    let error = ledger
        .apply(ApplyStock::new(ITEM, MAIN, 1, "receive").idempotency_key(long_key))
        .await
        .unwrap_err();
    assert!(matches!(error, LedgerError::InvalidKey));

    let error = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 1, at, ends_at, ""))
        .await
        .unwrap_err();
    assert!(matches!(error, LedgerError::InvalidOwner));

    let error = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 1, at, ends_at, long_owner))
        .await
        .unwrap_err();
    assert!(matches!(error, LedgerError::InvalidOwner));

    let error = ledger
        .claim(ClaimStock::new(ITEM, MAIN, 0, at, ends_at, "order:1"))
        .await
        .unwrap_err();
    assert!(matches!(error, LedgerError::InvalidQuantity(0)));

    let error = ledger
        .transfer(TransferStock::new(ITEM, MAIN, SHOP, 0))
        .await
        .unwrap_err();
    assert!(matches!(error, LedgerError::InvalidQuantity(0)));

    Ok(())
}
