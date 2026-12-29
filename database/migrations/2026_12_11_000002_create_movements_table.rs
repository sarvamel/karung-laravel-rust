use laravel::db::Transaction;

/// Create the append-only movement table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("karung_movements", |table| {
            table.id();
            table.string("item");
            table.string("location");
            table.integer("quantity");
            table.string("kind");
            table.string("reference").nullable();
            table.integer("claim_id").nullable();
            table.integer("pair_id").nullable();
            table.string("idempotency_key").nullable().unique();
            table.timestamp("created_at");

            table.index(["item", "location", "id"]);
            table.index(["item", "id"]);
            table.index(["created_at"]);
        })
        .await
}
