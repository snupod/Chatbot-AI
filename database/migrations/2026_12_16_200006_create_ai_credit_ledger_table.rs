use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_credit_ledger", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .references("users")
                .cascade_on_delete();
            // Saldo = Σ delta_micro. Mikro-IDR (1 IDR = 1_000_000) agar biaya
            // token pecahan yang dibulatkan 6 desimal di lama tetap eksak.
            table.big_integer("delta_micro");
            table.enumeration(
                "reason",
                ["purchase", "consume", "adjust", "refund-race"],
            );
            table.string("order_id").default("");
            table.string("note").default("");
            table.timestamps();

            table.index(["user_id", "created_at"]);
        })
        .await
}
