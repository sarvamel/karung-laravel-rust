# Note: kernel reduction (2026-12-11)

Status: decision. This supersedes `docs/notes/2026-12-10-inventory-models.md`, whose lot-aware
direction does not apply.

## Context

Version 0.1.0 was an inventory engine with items, SKUs, levels, movements, reservations, commands,
configuration, and a scheduled expiry task. It was useful for a bulk warehouse, but it mixed a small
stock kernel with a domain application. That made it a poor dependency for a warehouse, rental, or
cafe package: each one needed different records, keys, and policies, and the old model could not
express a booking interval or an opaque asset without bending `item_id` and `owner_id`.

The package now has one job: move numbers safely and record why. A domain package owns the words.

## Decision

`karung` 0.2.0 is a kernel with three records:

- `karung_balances`: `quantity` for one opaque `item` and `location`.
- `karung_movements`: an append-only signed change with an opaque `kind`, an optional `reference`,
  an optional `claim_id`, and an optional `idempotency_key`.
- `karung_claims`: a capacity hold on `[starts_at, ends_at)` for an opaque `owner`, with `consumed`
  and `released` units and a `Held`, `Consumed`, or `Released` status.

The public API is `Ledger` with `apply`, `transfer`, `claim`, `get_claim`, `claims`, `release`,
`consume`, `available`, `available_between`, `balance`, and `movements`. The input types are
`ApplyStock`, `TransferStock`, `ClaimStock`, `ReleaseClaim`, `ConsumeClaim`, `ClaimQuery`, and
`MovementQuery`; `ApplyResult`, `TransferResult`, and `ConsumeResult` return the records an
operation wrote.

`item`, `location`, `kind`, and `owner` are strings. The kernel trims them, checks their length, and
stores them. It does not parse a prefix or a number. A wrapper chooses keys such as `sku:TEA-01`,
`lot:TEA-01:LOT-9`, `asset:CAM-001`, or `pool:CHAIR`, and kinds such as `receive`, `issue`,
`rent_out`, or `return`.

## Why a claim, not a reservation

A reservation in 0.1.0 held a quantity against a level with an expiry. That works for a checkout
timer, but not for a booking next month, and not for a pool of identical units that several bookings
reuse at different times.

A claim holds capacity on a half-open interval. It does not change the balance. `available` subtracts
the claims active at one instant, and `available_between` subtracts the peak concurrency of the
claims that overlap an interval. Sequential bookings of one pool therefore fit; overlapping bookings
do not.

`consume` is the bridge from a promise to a physical move: it lowers the balance and the claim's open
units together. `release` drops the promise without a movement, and can free part of it through a
cumulative `released` total. A claim that is past its end stops counting against capacity but keeps
its row until the wrapper releases or consumes it; the kernel has no clock, scheduler, or expiry
status.

`get_claim` and `claims` are read-side additions. They let a wrapper show booking state and find
stale holds without duplicating the claim table, but they do not add a domain concept: the filters
are item, location, owner, status, interval, and ID.

`apply`, `transfer`, and `consume` return the movements they wrote so a wrapper can store an audit
link in the same transaction. `MovementQuery` also accepts a half-open time window, which warehouse
audits need as much as rentals do.

## Why no domain records

The kernel rejects item masters, SKUs, lots, serials, suppliers, purchase orders, costing, pricing,
stocktakes, bookings, and order status. They are all wrapper concerns. Adding one of them would force
every other wrapper to carry it, and would create a second source of truth for the same stock.

The old `adjust` operation is now a signed `apply`. The old `commit` is now `consume`. The old
`issue` is `apply` with a negative delta. The old `reserve` is `claim` plus `consume` when the hold
becomes a move.

## Consequences

- A wrapper must define keys, kinds, status codes, and policies. That is more work than 0.1.0, and it
  is the point: the wrapper owns its domain.
- The kernel does not migrate 0.1.0 data. A project that needs its history must write an explicit
  import or accept a clean break.
- A negative `apply` and a `transfer` check claims active at `now`, not future claims. A wrapper that
  must protect a future booking keeps the units out of circulation itself.
- Timestamps are stored to the whole second. `claim` truncates its interval to seconds before it
  validates and stores it, so a retry compares equal to the row it wrote.
- Idempotency keys are unique per table. A wrapper should namespace them by operation, such as
  `order:42:claim` and `order:42:consume`.
- A transfer stores its key on the outgoing movement, so the key covers the source side of the move.
  A wrapper should use a key that is unique per transfer, because a changed destination is not
  detectable from the keyed row.
- The kernel does not prune claims or movements. A wrapper that needs retention rules owns them, and
  must not delete rows that its own history needs.

## Verification

- `tests/ledger.rs` covers balances, negative changes, claims at boundaries, peak concurrency,
  claim reads and filters, partial release, consume and release lifecycles, idempotent retries, key
  conflicts, movement time filters and paging, and input validation.
- The same suite runs against SQLite, PostgreSQL, and MySQL through `just test-pg` and
  `just test-mysql`.
- `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, the
  documentation tests, and rustdoc with warnings denied run in CI.

## Alternatives rejected

- Keep 0.1.0 and add lot columns: rejected because a second lot or a second unit breaks the level
  key, and because a rental asset is not a quantity of a SKU.
- Add booking and asset tables to this crate: rejected because they are domain records, not kernel
  records, and each wrapper needs different fields.
- Keep the old commands and config for compatibility: rejected because they encode defaults the
  kernel no longer has, and a wrapper can offer its own commands with its own vocabulary.
- Automatic data migration from 0.1.0: rejected because the old `item_id`, `owner_id`, and
  reservation statuses have no single correct mapping to opaque keys and claims. A silent mapping
  would be harder to audit than an explicit import.
