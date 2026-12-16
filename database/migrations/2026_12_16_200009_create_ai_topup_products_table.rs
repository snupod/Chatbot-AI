use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_topup_products", |table| {
            table.id();
            table
                .foreign_id("settings_id")
                .references("ai_pricing_settings")
                .cascade_on_delete();
            // Id produk teks lama (mis. 'topup_25k').
            table.string("product_id");
            table.string("label");
            // Nominal saldo (IDR) yang ditambahkan.
            table.big_integer("amount").unsigned();
            // Harga bayar (IDR).
            table.big_integer("price").unsigned();
            table.integer("urutan").default(0);
            table.timestamps();

            table.unique(["settings_id", "product_id"]);
            table.index(["settings_id", "urutan"]);
        })
        .await
}
