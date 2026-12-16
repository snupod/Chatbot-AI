use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invoices", |table| {
            table.id();
            table.string("order_id").length(120).unique();
            table.string("number").length(40).unique();
            table
                .foreign_id("user_id")
                .references("users")
                .restrict_on_delete();
            table.string("buyer_name");
            table.string("buyer_email");
            table.string("item_title");
            table.big_integer("amount");
            table.big_integer("discount_amount").default(0);
            table.string("payment_type");
            table.timestamp("paid_at");
            table.boolean("mock").default(false);
            table.timestamp("emailed_at").nullable();
            // Tanpa default DB: actions terbitkan selalu mengisi epoch (paritas default lama).
            table.timestamp("email_retry_at");
            table.string("email_lease").length(64).nullable();
            table.timestamps();

            table.index(["user_id", "created_at"]);
            table.index(["email_retry_at"]);
        })
        .await
}
