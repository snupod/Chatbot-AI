use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .references("users")
                .restrict_on_delete();
            table.string("product_id");
            table.string("product_label");
            table.enumeration("product_kind", ["subscription", "topup"]);
            table.big_integer("product_amount");
            table.string("order_id").length(120).unique();
            table.big_integer("gross_amount");
            table
                .enumeration("status", ["pending", "settlement", "expire", "cancel", "deny", "refund"])
                .default("pending");
            table.string("snap_token").default("");
            table.string("redirect_url").length(500).default("");
            table.string("payment_type").default("");
            table.json("webhook_payload").nullable();
            table.timestamp("settled_at").nullable();
            table.boolean("fulfillment_pending").default(false);
            table.string("fulfillment_lease").length(64).nullable();
            table.timestamp("fulfillment_lease_until").nullable();
            table.timestamps();

            table.index(["user_id", "created_at"]);
        })
        .await
}
