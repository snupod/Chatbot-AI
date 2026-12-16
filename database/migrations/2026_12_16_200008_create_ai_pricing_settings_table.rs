use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ai_pricing_settings", |table| {
            table.id();
            // Kunci singleton, selalu 'default'.
            table.string("key").unique().default("default");
            table.string("currency").default("IDR");
            // Tarif per 1.000.000 token (IDR), masuk akal bulat.
            table.big_integer("input_per_1m").unsigned().default(150000);
            table.big_integer("output_per_1m").unsigned().default(75000);
            table.big_integer("cache_per_1m").unsigned().default(30000);
            // Nominal minimum top-up saldo custom (IDR).
            table.big_integer("min_topup_amount").unsigned().default(10000);
            // Persentase pajak langganan (mis. PPN 11); 0 = tanpa pajak.
            table.double("tax_percent").default(0);
            table.timestamps();
        })
        .await
}
