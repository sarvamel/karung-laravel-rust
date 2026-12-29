# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.2.0 - 2026-12-11

### Changed

- The package is now a kernel. `Ledger` replaces `Inventory` and stores only balances, movements, and
  claims. It does not know what an item, location, kind, or owner means.
- `item`, `location`, `kind`, and `owner` are opaque, trimmed strings. A wrapper defines conventions
  such as `sku:TEA-01`, `lot:TEA-01:LOT-9`, or `asset:CAM-001`.
- Availability is derived from a balance and the open claims active at a requested time. A claim
  holds capacity on `[starts_at, ends_at)` and never changes the balance.
- `consume` turns part of a claim into a movement and lowers the balance. `release` drops the open
  units without a movement, in full or in part.
- `apply`, `transfer`, and `consume` return the records they wrote, including movement IDs. A wrapper
  can link its own document to the audit trail without a second query.
- The three tables are `karung_balances`, `karung_claims`, and `karung_movements`.
- `LedgerError` replaces `StockError` and carries no HTTP status. A wrapper maps its variants.

### Added

- `Ledger::apply`, `transfer`, `claim`, `get_claim`, `claims`, `release`, `consume`, `available`,
  `available_between`, `balance`, and `movements`.
- `ApplyStock`, `TransferStock`, `ClaimStock`, `ReleaseClaim`, `ConsumeClaim`, `ClaimQuery`, and
  `MovementQuery` input types.
- `ApplyResult`, `TransferResult`, and `ConsumeResult` return types, with the balance or claim and the
  movement rows an operation wrote.
- Idempotency keys on `apply`, `transfer`, `claim`, and `consume`, backed by unique indexes.
- `available_between`, which uses the peak concurrency of overlapping claims so sequential bookings
  of one pool can all fit.
- Claim reads by ID and by query, with item, location, owner, status, interval, and ID filters.
- Partial claim release through a cumulative `released` column, without a movement.
- Movement queries with item, location, kind, and time filters and ID-based paging.
- Balance and movement locks, with transfers locking both balances in primary-key order, and a
  `pair_id` linking the two sides of a transfer.
- SQLite, PostgreSQL, and MySQL test coverage for the new kernel.

### Removed

- `Inventory`, `StockItem`, `StockLevel`, `StockMovement`, `StockReservation`, `MovementKind`,
  `ReservationStatus`, `NewItem`, `Owner`, and the `src/services/inventory/` module.
- `karung:item:create`, `karung:receive`, `karung:issue`, `karung:adjust`, `karung:transfer`,
  `karung:reserve`, `karung:release`, `karung:commit`, `karung:stock`, `karung:show`, and
  `karung:expire` commands.
- The `karung:expire` scheduled task.
- `KARUNG_DEFAULT_LOCATION` and `KARUNG_RESERVATION_TTL_MINUTES` configuration.
- The `karung_items`, `karung_levels`, and `karung_reservations` tables.

There is no automatic migration from 0.1.0. See [Installation](docs/installation.md#upgrading-from-01).

## 0.1.0 - 2026-12-10

### Added

- `Inventory` with `add_item`, `find_item`, `receive`, `issue`, `adjust`, `transfer`, `reserve`,
  `release`, `commit`, `expire`, `level`, `levels`, `available`, `movements`, `reservations`, and
  `open_reservations`.
- One level per item and location, with `quantity`, `reserved`, and a computed `available`.
- SKUs normalized to upper-case, locations and owner classes to lower-case, so uniqueness behaves
  the same on SQLite, PostgreSQL, and MySQL.
- An append-only movement ledger for receive, issue, adjust, transfer, and commit.
- Time-limited reservations with `Held`, `Committed`, `Released`, and `Expired` states.
- Row locking with `lock_for_update` so two holds cannot take the same units.
- A scheduled `karung:expire` task that frees holds whose time passed.
- `karung:item:create`, `karung:receive`, `karung:issue`, `karung:adjust`, `karung:transfer`,
  `karung:reserve`, `karung:release`, `karung:commit`, `karung:stock`, `karung:show`, and
  `karung:expire` commands.
- `karung_items`, `karung_levels`, `karung_movements`, and `karung_reservations` migrations.
- `KARUNG_DEFAULT_LOCATION` and `KARUNG_RESERVATION_TTL_MINUTES` configuration.
- `StockError` with HTTP statuses for expected failures.
- SQLite, PostgreSQL, and MySQL test jobs, a playground smoke test, rustdoc with warnings denied, and
  a publish dry run in CI.
