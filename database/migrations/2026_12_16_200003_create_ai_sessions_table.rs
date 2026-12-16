use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_sessions", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .references("users")
                .cascade_on_delete();
            table.enumeration("tool", ["documents", "medical"]);
            table.string("title").default("Percakapan baru");
            table.timestamps();

            table.index(["user_id", "updated_at"]);
        })
        .await
}
