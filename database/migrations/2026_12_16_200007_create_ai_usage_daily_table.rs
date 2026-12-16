use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_usage_daily", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .references("users")
                .cascade_on_delete();
            // Tanggal UTC 'YYYY-MM-DD' sebagai kolom date asli.
            table.date("date");
            table.big_integer("user_messages").unsigned().default(0);
            table.big_integer("tokens_used").unsigned().default(0);
            table.big_integer("input_tokens").unsigned().default(0);
            table.big_integer("output_tokens").unsigned().default(0);
            table.big_integer("cache_tokens").unsigned().default(0);
            // Biaya terpakai hari ini dalam mikro-IDR (lihat ai_credit_ledger).
            table.big_integer("cost_used_micro").default(0);
            // Tanpa updated_at: baris harian hanya naik lewat increment hasil
            // klaim kuota (paritas skema lama tanpa timestamps).
            table.timestamp("created_at");

            table.unique(["user_id", "date"]);
        })
        .await
}
