use laravel::db::Transaction;

/// Create the claim table: capacity held on an interval of time.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("karung_claims", |table| {
            table.id();
            table.string("item");
            table.string("location");
            table.integer("quantity");
            table.integer("consumed").default(0);
            table.integer("released").default(0);
            table.timestamp("starts_at");
            table.timestamp("ends_at");
            table.string("status");
            table.string("owner");
            table.string("reference").nullable();
            table.string("idempotency_key").nullable().unique();
            table.timestamps();

            table.index(["item", "location", "status"]);
            table.index(["owner"]);
        })
        .await
}
