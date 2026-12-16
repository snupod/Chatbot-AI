//! Seeder modul akun: akun admin dari env, aman dijalankan ulang.
//!
//! Atur lewat env: `ADMIN_NAME` (bawaan "Administrator"), `ADMIN_EMAIL`, `ADMIN_PASSWORD`.
//! Bila email/sandi kosong, seeder melewatkan diri (hanya mencatat info) supaya
//! `migrate --seed` di lingkungan tanpa identitas admin tetap aman.
//! Bila email sudah terdaftar, akun itu tidak diubah (tidak mempromosikan diam-diam).

use laravel::model::create;

use super::domain::akun::normalisasi_email;
use super::models::{Role, User};

/// Buat admin awal bila dikonfigurasi lewat env.
/// Dipanggil oleh seeder utama aplikasi.
pub async fn jalan() -> laravel::Result<()> {
    let email = std::env::var("ADMIN_EMAIL").unwrap_or_default();
    let sandi = std::env::var("ADMIN_PASSWORD").unwrap_or_default();
    let email = normalisasi_email(email.trim());
    if email.is_empty() || sandi.trim().is_empty() {
        tracing::info!("seeder akun dilewati: ADMIN_EMAIL/ADMIN_PASSWORD belum diatur");
        return Ok(());
    }
    let name = std::env::var("ADMIN_NAME").unwrap_or_default().trim().to_owned();
    let name = if name.is_empty() {
        "Administrator".to_owned()
    } else {
        name
    };

    User::first_or_create(
        User::email.eq(&email),
        create!(User {
            name: &name,
            email: &email,
            email_verified_at: laravel::now(),
            password: sandi.as_str(),
            password_set: true,
            role: Role::Admin,
        }),
    )
    .await?;
    Ok(())
}
