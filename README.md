# karung-laravel

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-lockup-dark.svg">
    <img src="assets/logo-lockup.svg" alt="karung" width="420">
  </picture>
</p>

A low-level quantity ledger for [Laravel for Rust](https://crates.io/crates/laravel-rust).
`karung` stores a balance per opaque item and location, an append-only movement log, and claims that
hold capacity on a time interval.

It is a kernel for higher-level inventory packages: warehouse, rental, cafe, and anything else that
needs numbers to move safely. It does not know what an item, a location, a movement kind, or a claim
owner means. It has no item master, SKU, lot, supplier, booking, HTTP status, command, schedule, or
configuration. A wrapper package defines those.

## Install

```toml
[dependencies]
karung-laravel = "0.2"
```

```rust
use laravel::Application;
use karung_laravel::KarungServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(KarungServiceProvider);
    })
    .create();
```

Run `laravel migrate`. The package creates `karung_balances`, `karung_claims`, and
`karung_movements`, and registers the `Ledger` singleton.

The package does not choose a database driver. Enable the driver you use on your own `laravel-rust`
dependency, such as `database-postgres` or `database-sqlite`.

## Quick start

```rust
use laravel::container::Inject;
use laravel::time::{Dates, ToSpan};
use karung_laravel::{ApplyStock, ClaimStock, ConsumeClaim, Ledger};

async fn checkout(ledger: Inject<Ledger>) -> Result<(), karung_laravel::LedgerError> {
    ledger
        .apply(ApplyStock::new("sku:TEA-01", "main", 10, "receive"))
        .await?;

    let starts_at = laravel::now().timestamp();
    let ends_at = starts_at.plus(30.minutes());

    let claim = ledger
        .claim(ClaimStock::new(
            "sku:TEA-01",
            "main",
            2,
            starts_at,
            ends_at,
            "order:42",
        ))
        .await?;

    // Payment cleared, so the held units leave the balance.
    ledger.consume(ConsumeClaim::new(claim.id, 2)).await?;

    Ok(())
}
```

`apply` and `transfer` lock the balance rows they change, so two concurrent writes cannot read the
same quantity. `claim` locks the balance while it checks the peak capacity on the interval, so two
checkouts cannot claim the same units. `consume` locks the claim and the balance together.

Retrying `apply`, `transfer`, `claim`, or `consume` with the same idempotency key does not write
again; it returns the current records plus the movements the first call wrote. Within one record type,
reusing the key for different parameters returns `KeyConflict`. Keys are unique per table, so
namespace them by operation:

```rust
use karung_laravel::ApplyStock;

ledger
    .apply(ApplyStock::new("sku:TEA-01", "main", 10, "receive").idempotency_key("po-1:line-3"))
    .await?;
```

A transfer stores its key on the outgoing movement, so the key identifies the source side of the
move. The ledger cannot tell a retry with a different destination from the original, so use a key
that is unique per transfer, such as `transfer:01J...`, rather than one derived only from the source.

`LedgerError` carries no HTTP status. A wrapper maps its variants to the statuses its API uses.

## Operations

| Method | Effect |
| --- | --- |
| `apply(ApplyStock)` | Add or remove a signed quantity at one item and location |
| `transfer(TransferStock)` | Move a quantity between two locations of one item |
| `claim(ClaimStock)` | Hold capacity on `[starts_at, ends_at)` for one owner |
| `get_claim(claim_id)` | The claim with that ID, or `None` |
| `claims(ClaimQuery)` | Claims newest first, filtered by item, location, owner, status, and interval |
| `release(ReleaseClaim)` | Free all or part of a held claim's open units |
| `consume(ConsumeClaim)` | Turn part of a held claim into a movement and lower the balance |
| `available(item, location, at)` | Units free at one instant |
| `available_between(item, location, start, end)` | Largest quantity that fits anywhere on an interval |
| `balance(item, location)` | The stored balance row, or `None` |
| `movements(MovementQuery)` | Movements newest first, filtered by item, location, kind, and time, and paged by ID |

`apply`, `transfer`, and `consume` return the records they wrote:

- `apply` returns `ApplyResult { balance, movement }`.
- `transfer` returns `TransferResult { source, destination, outgoing, incoming }`. The two movements
  point at each other through `pair_id`.
- `consume` returns `ConsumeResult { claim, movement }`.

A wrapper can store a movement ID without querying the log again.

The input types live in `karung_laravel`:

- `ApplyStock::new(item, location, delta, kind)`, with `.reference(..)` and `.idempotency_key(..)`.
- `TransferStock::new(item, from, to, quantity)`, with `.kind(..)` (default `transfer`),
  `.reference(..)`, and `.idempotency_key(..)`.
- `ClaimStock::new(item, location, quantity, starts_at, ends_at, owner)`, with `.reference(..)` and
  `.idempotency_key(..)`.
- `ReleaseClaim::new(claim_id)`, with `.released_total(n)` for a partial release. A bare `i64` also
  works, so `ledger.release(claim.id)` releases every open unit.
- `ConsumeClaim::new(claim_id, quantity)`, with `.kind(..)` (default `consume`), `.reference(..)`,
  and `.idempotency_key(..)`.
- `ClaimQuery::new()`, with `.item(..)`, `.location(..)`, `.owner(..)`, `.status(..)`,
  `.overlapping(start, end)`, `.before(id)`, and `.limit(n)` (clamped to 1–100).
- `MovementQuery::new()`, with `.item(..)`, `.location(..)`, `.kind(..)`, `.from(at)`, `.to(at)`,
  `.between(start, end)`, `.before(id)`, and `.limit(n)` (clamped to 1–100).

## The model

- `Balance`: `quantity` on hand for one opaque item and location. The pair is unique, and the
  quantity never drops below zero.
- `Movement`: an append-only signed change with a wrapper-defined `kind`, an optional `reference`, an
  optional `claim_id`, an optional `pair_id` linking the two sides of a transfer, and an optional
  `idempotency_key`.
- `Claim`: `quantity` held on `[starts_at, ends_at)` for an opaque `owner`, plus how many units have
  been `consumed` and `released`. A claim is `Held`, `Consumed`, or `Released`.

Keys are strings, and the kernel stores them without interpreting them. A wrapper chooses the
convention:

| Wrapper key | Example |
| --- | --- |
| `item` | `sku:TEA-01`, `asset:CAM-001`, `pool:CHAIR` |
| `location` | `main`, `branch:bandung`, `bin:A-01` |
| `kind` | `receive`, `issue`, `rent_out`, `return`, `waste` |
| `owner` | `order:42`, `booking:01J...`, `transfer:...` |

`available = quantity - open claims active at the requested time`, clamped at zero, where a claim's
open units are `quantity - consumed - released`. It is computed, never stored, so it cannot drift
from its inputs. Claims do not change the balance; `consume` is the only operation that turns a claim
into stock leaving.

## Scope

`karung` is deliberately smaller than an inventory application.

- One unit per item. There is no unit conversion; a wrapper stores quantities in its base unit.
- No lots, serials, expiry dates, or FEFO. A wrapper that needs them uses a key such as
  `lot:TEA-01:LOT-9` or keeps an asset registry of its own.
- No suppliers, purchase orders, costing, pricing, or stocktakes. A movement's `reference` is an
  opaque string the wrapper can use for any of them.
- No backorders or overbooking. A balance cannot go negative; a claim cannot exceed capacity. A
  wrapper decides whether to waitlist, split, or reject.
- No commands, schedule, configuration, or HTTP responses. The provider only registers migrations
  and the service.

The kernel suits a warehouse that records receipts, issues, transfers, and order holds; a rental that
claims a pool on a booking interval and consumes at pickup; and a cafe that applies sales against
ingredients. Each wrapper owns its domain rules.

## Claims and time

A claim covers `[starts_at, ends_at)`. A claim ending at `t` and one starting at `t` do not overlap.
`available_between` returns the peak concurrency, not the sum of every claim, so sequential bookings
of the same pool can all fit.

A negative `apply` and a `transfer` check the claims active at `now`. A future claim does not stop
stock from leaving today; it only constrains operations and new claims during its interval. A wrapper
that must protect a future promise keeps the units out of circulation itself.

The kernel does not expire claims. A claim past its end stops counting against capacity, but its row
stays `Held` until the wrapper calls `release` or `consume`. `release` is idempotent.

`release` can free part of a claim. `ReleaseClaim::released_total(n)` sets the cumulative number of
units released, so a retry with the same total does nothing. A claim with some released units that
still holds the rest stays `Held`; a claim with no open units becomes `Released` when at least one
unit was released, or `Consumed` when every unit was consumed.

Timestamps are stored to the whole second. `claim` truncates its interval to seconds before it
validates and stores it, so a retry compares equal to the row it wrote. `MovementQuery` truncates
`from` and `to` the same way; `from` is inclusive and `to` is exclusive.

## Tests

```sh
cargo test -p karung-laravel --all-targets --features sqlite
cargo test -p karung-laravel --doc --features sqlite
cargo test -p playground
```

With Docker available, `just test-pg` and `just test-mysql` run the same suite against PostgreSQL and
MySQL.

## Documentation

- [Introduction](docs/introduction.md): the kernel model, invariants, and scope.
- [Usage](docs/usage.md): every operation, idempotency, and error handling.
- [Architecture](docs/architecture.md): how `src/` is grouped and where new files go.
- [Installation](docs/installation.md): setup, drivers, and local development.
- [Brand](docs/brand.md): logo assets, DNA values, and usage rules.
- [Releasing](docs/releasing.md): how a version is verified and published.
- [Kernel reduction](docs/notes/2026-12-11-kernel-reduction.md): why 0.2.0 replaced the inventory
  engine with a ledger.

## License

MIT. See [LICENSE.md](LICENSE.md).
