# Installation

## In an application

Add the crate and register the provider:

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

Run the application's migrations:

```sh
laravel migrate
```

The provider registers the package's migration directory and the `Ledger` singleton. It registers
nothing else: no configuration section, no console commands, and no scheduled task. A wrapper package
owns those.

The package creates three prefixed tables:

- `karung_balances`: one row per opaque item and location.
- `karung_claims`: capacity held on `[starts_at, ends_at)`.
- `karung_movements`: the append-only movement log.

The package does not select a database driver. The application enables the driver it uses on its own
`laravel-rust` dependency, such as `database-postgres` or `database-sqlite`.

## Upgrading from 0.1

0.2.0 is a clean break with a new schema. The old `karung_items`, `karung_levels`,
`karung_movements`, and `karung_reservations` tables are not migrated. A project that used 0.1
should either start from an empty database or move its data in an explicit, reviewed migration:
import each old level as a balance, each old movement as a movement, and decide which reservations
become claims or are dropped.

The old `Inventory` type, `StockError`, commands, and `KARUNG_*` environment variables no longer
exist. Replace calls with the `Ledger` operations in [Usage](usage.md), and map `LedgerError` in the
wrapper.

## While developing the package

Use a path dependency from an application:

```toml
[dependencies]
karung-laravel = { path = "../karung-laravel-rust" }
```

To test a local checkout against an application that already depends on the registry version, use a
temporary patch:

```toml
[patch.crates-io]
karung-laravel = { path = "../karung-laravel-rust" }
```

Do not commit the patch unless the application is intentionally tracking the local checkout.

## Requirements

- Rust 1.99 or newer.
- A database. The package tests default to SQLite in memory; the playground and the PostgreSQL/MySQL
  recipes need Docker.
- A `laravel-rust` version that provides `db::Transaction`, `lock_for_update`, `first_or_create`, and
  `#[singleton]`. The crate targets `laravel-rust = "0.3"`.
