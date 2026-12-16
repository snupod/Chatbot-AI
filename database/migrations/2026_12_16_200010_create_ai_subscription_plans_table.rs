use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_subscription_plans", |table| {
            table.id();
            table
                .foreign_id("settings_id")
                .references("ai_pricing_settings")
                .cascade_on_delete();
            // Id paket teks lama (mis. 'pro_monthly').
            table.string("plan_id");
            table.string("label");
            // Durasi langganan (hari).
            table.integer("duration_days");
            // Harga subtotal sebelum pajak (IDR), setelah diskon jika ada.
            table.big_integer("price").unsigned();
            // Harga sebelum diskon/coret (IDR), untuk tampilan.
            table.big_integer("original_price").unsigned().nullable();
            table.string("discount_label").nullable();
            table.integer("urutan").default(0);
            table.timestamps();

            table.unique(["settings_id", "plan_id"]);
            table.index(["settings_id", "urutan"]);
        })
        .await
}
