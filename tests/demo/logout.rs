//! Reset otomatis saat logout lewat middleware grup `web`.

use app::modules::akun::models::User;
use laravel::db::{self, col, values};
use laravel::model::create;
use laravel::testing::prelude::*;

use super::dukungan;

/// Logout pengguna demo mengembalikan perubahan yang dibuat setelah baseline.
#[laravel::test(app = dukungan::aplikasi_demo)]
async fn sukses_demo_logout_mengembalikan_data(app: Application) -> laravel::Result<()> {
    dukungan::hapus_baseline().await?;
    let pengguna = create!(User::factory() {
        email: "demo-logout@contoh.id",
        password: "rahasia-benar",
    })
    .await?;

    app.command("demo:persiapan").await.assert_successful();

    db::table("users")
        .filter(col("id").eq(pengguna.id))
        .update(values! { name: "Nama Setelah Demo" })
        .await?;

    let masuk = app
        .post("/platform/login")
        .form([("email", pengguna.email.as_str()), ("password", "rahasia-benar")])
        .await;
    masuk.assert_redirect();

    app.post("/platform/logout")
        .with_cookies_from(&masuk)
        .await
        .assert_redirect();

    let kembali = User::find(pengguna.id).await?.expect("pengguna baseline");
    assert_eq!(kembali.name, pengguna.name);

    Ok(())
}

/// Tamu yang menembak logout tidak memicu reset.
#[laravel::test(app = dukungan::aplikasi_demo)]
async fn peringatan_demo_logout_tamu_tidak_mengembalikan_data(app: Application) -> laravel::Result<()> {
    dukungan::hapus_baseline().await?;
    let pengguna = create!(User::factory() {
        email: "demo-tamu@contoh.id",
        password: "rahasia-benar",
    })
    .await?;

    app.command("demo:persiapan").await.assert_successful();
    db::table("users")
        .filter(col("id").eq(pengguna.id))
        .update(values! { name: "Nama Setelah Demo" })
        .await?;

    app.post("/platform/logout").await;

    let sekarang = User::find(pengguna.id).await?.expect("pengguna");
    assert_eq!(sekarang.name, "Nama Setelah Demo");

    Ok(())
}
