# Usage

`Ledger` is the entry point. Resolve it from the container in a handler, a command, or a wrapper
service:

```rust
use laravel::container::Inject;
use karung_laravel::Ledger;

async fn stock(ledger: Inject<Ledger>) -> Result<String, karung_laravel::LedgerError> {
    let available = ledger.available("sku:TEA-01", "main", laravel::now().timestamp()).await?;

    Ok(format!("{available} boxes available"))
}
```

Outside a container, `Ledger::new()` builds a handle. It holds no state; the database does.

## Applying a change

```rust
use karung_laravel::ApplyStock;

ledger
    .apply(ApplyStock::new("sku:TEA-01", "main", 10, "receive").reference("PO-1"))
    .await?;

ledger
    .apply(ApplyStock::new("sku:TEA-01", "main", -2, "issue").reference("ORDER-9"))
    .await?;
```

- A positive delta adds stock and writes a movement with that delta.
- A negative delta removes stock. It fails with `InsufficientBalance` when the balance minus the
  claims active at `now` cannot cover it.
- A zero delta is rejected with `InvalidQuantity`.
- The movement's `kind` is required and opaque. The wrapper decides its vocabulary.

`apply` returns `ApplyResult { balance, movement }`. It creates the balance row on first use, so a
receipt at a new location does not need a setup step. The movement ID is the audit link to the change;
a wrapper can store it next to its own document without querying the log again.

## Transferring stock

```rust
use karung_laravel::TransferStock;

ledger
    .transfer(TransferStock::new("sku:TEA-01", "main", "shop", 3).reference("TR-4"))
    .await?;
```

A transfer locks both balances in primary-key order, so two transfers in opposite directions cannot
deadlock. It checks the source's availability against the claims active at `now`, writes a negative
movement at the source and a positive movement at the destination, and returns
`TransferResult { source, destination, outgoing, incoming }`. The two movements point at each other
through `pair_id`.

Both locations must differ; `SameLocation` otherwise. The default kind for both rows is `transfer`;
`.kind("stock_move")` overrides it.

## Claims

A claim holds capacity on `[starts_at, ends_at)`:

```rust
use laravel::time::{Dates, ToSpan};
use karung_laravel::ClaimStock;

let starts_at = laravel::now().timestamp();
let ends_at = starts_at.plus(2.hours());

let claim = ledger
    .claim(ClaimStock::new(
        "pool:CHAIR",
        "branch:bandung",
        4,
        starts_at,
        ends_at,
        "booking:01J8Z",
    ))
    .await?;
```

The claim succeeds when the balance has room for it next to the peak of the held claims that
overlap. It does not change the balance. `claim.open()` is `quantity - consumed - released`, never
below zero.

A claim's owner is opaque and can be any string up to 255 bytes. Use it to find the claim from the
wrapper's own tables, or store the claim ID there.

### Reading claims

```rust
use karung_laravel::ClaimQuery;

let stored = ledger.get_claim(claim.id).await?;
let held = ledger
    .claims(
        ClaimQuery::new()
            .owner("booking:01J8Z")
            .status(karung_laravel::ClaimStatus::Held),
    )
    .await?;
```

`get_claim` returns `Option<Claim>`. `claims` returns the newest claims first and accepts optional
filters for item, location, owner, status, and an interval that a claim overlaps. Pass
`ClaimQuery::before(id)` to page, and `.limit(n)` to bound the page (1–100).

The overlap filter uses the same half-open rule as availability: a claim matches when
`starts_at < end` and `ends_at > start`. A released or consumed claim still matches unless `status`
narrows the query.

### Consuming

```rust
use karung_laravel::ConsumeClaim;

ledger.consume(ConsumeClaim::new(claim.id, 2)).await?;
```

`consume` lowers the balance and the claim's open units by the same amount, writes a negative
movement with `claim_id`, and returns `ConsumeResult { claim, movement }`. A claim can be consumed in
several calls. When the claim has no open units left, the status becomes `Consumed` if nothing was
released, or `Released` if some units were freed earlier.

Consuming a `Released` or `Consumed` claim returns `ClaimClosed`. Consuming more than the open units
returns `ClaimOverConsumed` with the claim ID, requested quantity, and open quantity.

### Releasing

```rust
use karung_laravel::ReleaseClaim;

// Release every open unit.
ledger.release(claim.id).await?;

// Release up to three units in total.
ledger
    .release(ReleaseClaim::new(claim.id).released_total(3))
    .await?;
```

`release` frees open units without writing a movement. It writes no movement at all, because no
stock moves. `released_total(n)` is the cumulative number of units released from the claim, not the
additional amount. A retry with the same total returns the claim unchanged. Leave it unset to release
every open unit.

A partial release keeps the claim `Held` while it still has open units. When no open units remain,
the claim becomes `Released` if at least one unit was released. A claim that was already fully
consumed stays `Consumed`. A total above `quantity - consumed` returns `ClaimOverReleased`.

The kernel never expires a claim. A claim past `ends_at` stops counting against capacity but stays
`Held` until the wrapper releases or consumes it. A wrapper that releases expired bookings owns the
job and the policy.

## Reading availability

```rust
use laravel::time::ToSpan;

let now = laravel::now().timestamp();
let later = now.plus(1.hours());

let at_now = ledger.available("pool:CHAIR", "branch:bandung", now).await?;
let on_interval = ledger
    .available_between("pool:CHAIR", "branch:bandung", now, later)
    .await?;
```

`available` subtracts the held claims that cover one instant. A claim counts when
`starts_at <= at < ends_at`.

`available_between` subtracts the peak concurrency of the held claims that overlap the interval. A
claim that ends where another starts does not overlap it. The result is the largest quantity a new
claim may take anywhere on the interval, not the sum of the free space in different moments.

Both return zero when no balance exists at the location yet. `balance` returns `Option<Balance>`, so
a wrapper can distinguish "never stocked" from "stocked and empty".

## Reading movements

```rust
use karung_laravel::MovementQuery;

let page = ledger
    .movements(
        MovementQuery::new()
            .item("sku:TEA-01")
            .kind("receive")
            .limit(20),
    )
    .await?;
```

Movements come newest first, ordered by primary key. Filters are optional; values are normalized the
same way as writes. `limit` is clamped to 1–100.

`from` is inclusive and `to` is exclusive, so `.between(start, end)` selects `[start, end)`. Both are
truncated to whole seconds, matching the timestamp columns. A range that starts at or after its end
returns `InvalidInterval`.

To page, pass the ID of the last row of a page:

```rust
let next = ledger
    .movements(MovementQuery::new().before(page.last().unwrap().id))
    .await?;
```

A cursor of zero or less returns `InvalidCursor`. The primary key is the tiebreaker, so rows written
in the same second still page deterministically.

## Idempotency

`apply`, `transfer`, `claim`, and `consume` accept an optional idempotency key:

```rust
use karung_laravel::ApplyStock;

ledger
    .apply(ApplyStock::new("sku:TEA-01", "main", 10, "receive").idempotency_key("po-1:line-3"))
    .await?;
```

The first call writes. A retry with the same key returns the existing record without writing again:
`apply` and `transfer` return the current balances plus the movements written by the first call, and
`claim` and `consume` return the current claim (and, for `consume`, the first call's movement). A
retry that reuses the key for a different item, location, quantity, kind, reference, or claim returns
`KeyConflict`.

A transfer stores the key on the outgoing movement, so the key identifies the source side of the
move. The ledger cannot tell a retry with a different destination from the original. Use a key that
is unique per transfer, such as `transfer:01J...`, rather than a key derived only from the source.

Keys are trimmed, and an empty key means no key. A key longer than 191 bytes returns `InvalidKey`.
The unique index is per table, so a wrapper should namespace its keys by operation, such as
`order:42:claim` and `order:42:consume`.

Idempotency is not a substitute for a transaction. A wrapper that writes its own row and a ledger
movement must run both in one `db::transaction`, or reconcile after a crash.

## Errors

`LedgerError` derives `thiserror::Error` and is `#[non_exhaustive]`. It carries no HTTP status; a
wrapper maps each variant to its API.

| Error | Meaning |
| --- | --- |
| `InvalidItem`, `InvalidLocation`, `InvalidKind`, `InvalidOwner` | A key is empty or too long |
| `InvalidReference`, `InvalidKey` | An optional string is too long |
| `InvalidQuantity(i64)` | A quantity is zero, negative, or out of range |
| `InvalidInterval` | A time range starts at or after its end |
| `SameLocation(String)` | A transfer uses one location twice |
| `BalanceNotFound(String, String)` | A locked balance row disappeared |
| `InsufficientBalance(item, location, requested, available)` | A change or claim cannot fit |
| `ClaimNotFound(i64)` | No claim has this ID |
| `ClaimClosed(i64, &'static str)` | The claim is `consumed` or `released` |
| `ClaimOverConsumed(claim, requested, open)` | A consume exceeds the open units |
| `ClaimOverReleased(claim, requested, releasable)` | A release total exceeds the units that can be freed |
| `MovementNotFound(i64)` | A paired transfer movement disappeared |
| `KeyConflict(String)` | The key already belongs to another operation |
| `QuantityOverflow` | An addition or subtraction left the `i64` range |
| `InvalidCursor(i64)` | A claim or movement page cursor is not positive |
| `Database(laravel::Error)` | The store rejected the write |

A wrapper typically maps validation variants to 422, `InsufficientBalance` and `ClaimClosed` to 409,
`ClaimNotFound` to 404, and `Database` to 500. The kernel does not decide that.

## Wrappers

A warehouse wrapper might use `sku:*` for items, `bin:*` for locations, and `receive`, `issue`,
`adjust`, and `transfer` for kinds. It uses claims for order holds and `consume` when an order ships.

A rental wrapper might use `pool:CAMERA` or `asset:CAM-001` for items, `branch:*` for locations, and
`claim` on the booking interval. It consumes at pickup, releases on cancellation, and uses
`ReleaseClaim::released_total` when a booking shrinks. A no-show job uses `claims` to find expired
`Held` claims and releases them.

A cafe wrapper might use ingredient SKUs and outlet locations, applying negative movements on each
sale. It may not use claims at all.

In every case, the wrapper owns the keys, the meaning of a kind, the status codes, the clock policy,
and any extra tables for orders, bookings, assets, or recipes.
