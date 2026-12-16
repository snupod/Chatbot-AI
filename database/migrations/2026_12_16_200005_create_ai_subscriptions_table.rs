use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_subscriptions", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .unique()
                .references("users")
                .cascade_on_delete();
            // unique() pada ColumnDefinition harus mendahului references().
            table.enumeration("plan", ["pro"]).default("pro");
            table
                .enumeration("status", ["active", "expired"])
                .default("active");
            table.timestamp("started_at");
            table.timestamp("expires_at");
            table.string("last_order_id").default("");
            // Id mesin perpanjangan per orderId (idempotensi fulfillment).
            table.json("applied_order_ids").default("[]");
            table.timestamps();
        })
        .await
}
