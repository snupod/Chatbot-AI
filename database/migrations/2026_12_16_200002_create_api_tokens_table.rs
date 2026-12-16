//! Tabel token API bearer milik identitas: token login kredensial untuk klien
//! eksternal (mis. web AI) yang memanggil grup api dengan `Authorization: Bearer`.
//! Hanya hash token yang disimpan; token hidup sampai dicabut (DELETE) atau
//! `expires_at` terlampaui bila diisi. Pencabutan = hapus baris.

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("api_tokens", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name").default("ai-web");
            table.string("token_hash").unique();
            table.timestamp("last_used_at").nullable();
            table.timestamp("expires_at").nullable();
            table.timestamps();
        })
        .await
}
