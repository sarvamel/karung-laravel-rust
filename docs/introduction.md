# Introduction

`karung-laravel` is a quantity ledger for [Laravel for Rust](https://crates.io/crates/laravel-rust).
It answers three questions without knowing what the numbers mean:

1. How many units of an item sit at a location?
2. What changed, when, and why?
3. How many units are held for a caller on an interval of time?

The package is a kernel. It stores balances, movements, and claims. It does not own an item master,
a booking calendar, a supplier list, or an HTTP API. Those belong to a wrapper package.

## The model

- `Balance`: `quantity` on hand for one opaque item at one opaque location. The pair
  `(item, location)` is unique. The quantity never drops below zero.
- `Movement`: an append-only signed change to a balance. It carries the opaque `kind`, an optional
  `reference`, the claim that produced it, the other leg of a transfer when it is one, and an
  optional `idempotency_key`.
- `Claim`: `quantity` held on `[starts_at, ends_at)` for an opaque `owner`, with `consumed` and
  `released` units and a status of `Held`, `Consumed`, or `Released`.

`item`, `location`, `kind`, and `owner` are strings. The kernel trims them, checks their length, and
stores them. It never parses a prefix, a colon, or a number. A wrapper chooses the convention, such as
`sku:TEA-01`, `lot:TEA-01:LOT-9`, `asset:CAM-001`, or `pool:CHAIR`.

## Invariants

1. A balance quantity is zero or more.
2. A claim quantity is positive, and its interval starts before it ends.
3. A claim's consumed and released units never sum above its quantity.
4. Every change to a balance writes exactly one movement.
5. `available` is always derived: `quantity - open claims active at the requested time`, clamped at
   zero.
6. A held claim never takes more capacity than the balance has at any instant of its interval.
7. A retry with the same idempotency key does not write a second time.

`available` is computed, never stored. A balance that is deleted or edited outside the ledger cannot
drift a stored availability column, because there is no such column.

## Three records, two books

Balances say how much stock exists now. Movements explain how it got there. Claims say how much stock
is spoken for over time.

A claim does not change a balance. It is a promise about capacity, not a physical move. `consume`
turns part of that promise into a movement: the balance drops by the consumed quantity and the claim's
open units drop by the same amount. `release` drops the remaining promise without a movement, in full
or in part.

Keeping these separate matters. A warehouse can hold stock for an order without taking it off the
shelf. A rental can claim a pool for next week while the pool is still on the shelf today. A cafe can
apply a sale and leave no claim behind.

## Availability

`available(item, location, at)` subtracts the held claims that cover `at`.

`available_between(item, location, start, end)` subtracts the peak concurrency of the held claims that
overlap the interval. Two claims that meet at a boundary do not overlap, so they do not add. Two
claims that overlap each other do add, and a new claim must fit next to both.

`get_claim` and `claims` read the claim side without changing it. A wrapper uses them to show booking
state, find a claim by owner, or page a status. The overlap filter follows the same half-open rule as
availability.

The peak, not the sum, is the right measure: a new claim that spans the whole interval must be
available at every instant, so the tightest instant decides.

## Time and physical movement

A negative `apply` and a `transfer` check the claims active at `now`. They do not check future claims.
The kernel cannot know whether a future promise should block a physical movement today; a rental
wrapper may want it to, while a warehouse may not. A wrapper that needs the stronger rule keeps the
units out of circulation itself.

The kernel does not run a clock or a scheduler. A claim past its `ends_at` stops counting against
capacity, but its row stays `Held` until the wrapper releases or consumes it. There is no expiry
status and no background job.

Timestamps are stored to the whole second. `claim` truncates the interval to seconds before it
validates and stores it. A caller that passes a sub-second interval shorter than one second gets
`InvalidInterval`, because the stored interval would be empty.

## Concurrency

Every write locks the rows it reads:

- `apply` locks the balance before it reads or changes the quantity.
- `transfer` locks both balances in primary-key order, so opposite transfers cannot deadlock.
- `claim` locks the balance before it reads the overlapping claims.
- `consume` locks the claim, then the balance.
- `release` locks the claim, so a partial release cannot race a consume.

SQLite serializes writers instead of taking row locks. PostgreSQL and MySQL take the row locks the
calls ask for. The tests run on all three.

Idempotency keys use a unique index. A retry that finds the key returns the existing records instead
of writing again. `apply`, `transfer`, and `consume` also return the movement or movements of the
first call, so a wrapper can link its document to the audit trail. A retry that reuses a key for a
different operation returns `LedgerError::KeyConflict`. The check compares the stored operation's
item, location, quantity, kind, reference, and claim, not only the key.

## Why the tables are prefixed

The tables are `karung_balances`, `karung_claims`, and `karung_movements`. Rust modules already keep
`Balance` apart from an application's own types, but a database has one namespace, so the prefix keeps
migrations predictable.

## Drivers

The crate has no default database driver. Applications enable the one they use on their own
`laravel-rust` dependency. The crate's `sqlite`, `postgres`, and `mysql` features exist so the crate
can build on its own for CI, docs.rs, and `cargo publish`; they do not force a driver on an
application.
