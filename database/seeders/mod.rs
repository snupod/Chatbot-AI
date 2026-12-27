use laravel::db::seeder;
use laravel::model::create;

use crate::modules::akun::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    // Admin awal dari env (melewati diri bila ADMIN_EMAIL/ADMIN_PASSWORD kosong).
    crate::modules::akun::seeder::jalan().await?;

    // Pengaturan harga AI bawaan + 3 paket top-up (idempoten).
    crate::modules::chat::seeder::jalan().await?;

    // User test bawaan; factory model akun mendukung field yang sama.
    // first_or_create supaya db:seed aman dijalankan ulang.
    User::first_or_create(
        User::email.eq("test@example.com"),
        create!(User {
            name: "Test User",
            email: "test@example.com",
            email_verified_at: laravel::now(),
            password: "password",
            password_set: true,
        }),
    )
    .await?;

    Ok(())
}
