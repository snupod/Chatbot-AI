//! Proses `akun_token_api` — token bearer: 25 terbitan token lewat actions
//! (hash + insert) dalam anggaran longgar.

use std::time::{Duration, Instant};

use app::modules::akun::{actions, models::User};
use app::testing::performa::periksa;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
#[ignore = "suite performa dijalankan terpisah (release)"]
async fn performa_akun_token_api(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password", is_active: true }).await?;

    let mulai = Instant::now();
    for i in 0..25 {
        let token = actions::terbitkan_token(&user, Some(&format!("performa-{i}")))
            .await
            .expect("terbitkan token performa harus sukses");
        assert_eq!(token.len(), 64, "token terbitan 64 karakter");
    }
    periksa(
        "akun_token_api 25 terbitan token",
        Duration::from_secs(5),
        mulai.elapsed(),
    );
    app.assert_database_count("api_tokens", 25).await;
    Ok(())
}
