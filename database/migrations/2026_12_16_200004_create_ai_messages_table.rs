use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_messages", |table| {
            table.id();
            table
                .foreign_id("session_id")
                .references("ai_sessions")
                .cascade_on_delete();
            table.enumeration("role", ["user", "assistant"]);
            table.text("text");
            // Lampiran advisori [{name,size}] saja — berkas asli tidak disimpan
            // layanan AI (paritas skema Mongo lama).
            table.json("attachments").nullable();
            table.timestamps();

            table.index(["session_id", "created_at"]);
        })
        .await
}
