//! Proses `akun_masuk` — masuk sesi: 10 login HTTP (hash + regenerasi sesi)
//! dalam anggaran longgar.

use std::time::{Duration, Instant};

use app::modules::akun::models::User;
use app::testing::performa::periksa;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
#[ignore = "suite performa dijalankan terpisah (release)"]
async fn performa_akun_masuk(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password", is_active: true }).await?;

    let mulai = Instant::now();
    for _ in 0..10 {
        app.post("/auth/login")
            .json(json!({ "email": user.email, "password": "password" }))
            .await
            .assert_ok();
    }
    periksa("akun_masuk 10 login sesi", Duration::from_secs(5), mulai.elapsed());
    Ok(())
}
