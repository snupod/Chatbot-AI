//! Perluas `users` (dibuat migrasi scaffold `0001_01_01_000000`) dengan kolom identitas
//! lama: penanda sandi diatur sendiri, peran, bio, avatar, status aktif.
//! `email_verified_at` sudah ada dari scaffold sehingga tidak ditambah ulang.
//! Alter didukung schema builder (docs schema.md `alter`); satu perubahan dalam satu
//! berkas karena MariaDB menerbitkan commit implisit pada DDL (docs migrations.md).

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.after("email_verified_at", |table| {
                table.boolean("password_set").default(false);
                table.enumeration("role", ["student", "admin"]).default("student");
                table.string("bio").default("");
                table.string("avatar_url").default("");
                table.boolean("is_active").default(true);
            });
            table.index(["role", "is_active"]);
        })
        .await
}
