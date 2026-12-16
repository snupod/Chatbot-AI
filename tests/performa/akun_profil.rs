//! Proses `akun_profil` — ubah profil sendiri: 25 pembaruan lewat actions
//! (update satu baris) dalam anggaran longgar.

use std::time::{Duration, Instant};

use app::modules::akun::{actions, models::User};
use app::testing::performa::periksa;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
#[ignore = "suite performa dijalankan terpisah (release)"]
async fn performa_akun_profil(_app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password", is_active: true }).await?;

    let mulai = Instant::now();
    for i in 0..25 {
        actions::ubah_profil(
            user.id,
            actions::UbahProfil {
                name: Some(format!("Nama Performa {i}")),
                bio: Some("Bio uji performa profil".to_owned()),
                avatar_url: None,
            },
        )
        .await
        .expect("ubah profil performa harus sukses");
    }
    periksa(
        "akun_profil 25 pembaruan profil",
        Duration::from_secs(5),
        mulai.elapsed(),
    );
    Ok(())
}
