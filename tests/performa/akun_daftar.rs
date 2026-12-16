//! Proses `akun_daftar` — pendaftaran akun publik: 25 pendaftaran lewat
//! actions (insert + hash sandi) dalam anggaran longgar.

use std::time::{Duration, Instant};

use app::modules::akun::actions;
use app::testing::performa::periksa;
use laravel::hash::Password;
use laravel::testing::prelude::*;

#[laravel::test]
#[ignore = "suite performa dijalankan terpisah (release)"]
async fn performa_akun_daftar(app: Application) -> laravel::Result<()> {
    let mulai = Instant::now();
    for i in 0..25 {
        let email = format!("performa-daftar-{i}@contoh.id");
        actions::daftar("Pengguna Performa", &email, &Password::from("sandi-rahasia"))
            .await
            .expect("daftar performa harus sukses");
    }
    periksa(
        "akun_daftar 25 pendaftaran (hash + insert)",
        Duration::from_secs(5),
        mulai.elapsed(),
    );
    app.assert_database_count("users", 25).await;
    Ok(())
}
