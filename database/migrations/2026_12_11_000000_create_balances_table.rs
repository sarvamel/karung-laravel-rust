use laravel::db::Transaction;

/// Create the balance table: one row per opaque item and location.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("karung_balances", |table| {
            table.id();
            table.string("item");
            table.string("location");
            table.integer("quantity").default(0);
            table.timestamps();

            table.unique(["item", "location"]);
        })
        .await
}
