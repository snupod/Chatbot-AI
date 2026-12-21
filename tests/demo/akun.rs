//! Command `demo:akun`: akun admin demo yang langsung bisa dipakai masuk.

use app::modules::akun::models::User;
use laravel::db::{self, values};
use laravel::testing::prelude::*;

use super::dukungan;

/// Akun demo dibuat sekali (idempoten), beserta contoh percakapannya, dan bisa dipakai login.
#[laravel::test(app = dukungan::aplikasi_demo)]
async fn sukses_demo_akun_bisa_masuk(app: Application) -> laravel::Result<()> {
    app.command("demo:akun").await.assert_successful();
    app.command("demo:akun").await.assert_successful();

    app.assert_database_count("users", 1).await;
    app.assert_database_count("ai_sessions", 1).await;
    app.assert_database_count("ai_messages", 2).await;

    let pengguna = User::query()
        .filter(User::email.eq(app::demo::akun::EMAIL))
        .first()
        .await?
        .expect("akun demo");

    app.post("/platform/login")
        .form([("email", app::demo::akun::EMAIL), ("password", app::demo::akun::SANDI)])
        .await
        .assert_redirect()
        .assert_authenticated_as(&pengguna);

    Ok(())
}

/// Akun demo ikut tersimpan di baseline, jadi tetap bisa masuk setelah reset.
#[laravel::test(app = dukungan::aplikasi_demo)]
async fn sukses_demo_akun_tetap_ada_setelah_reset(app: Application) -> laravel::Result<()> {
    dukungan::hapus_baseline().await?;
    app.command("demo:akun").await.assert_successful();
    app.command("demo:persiapan").await.assert_successful();

    db::table("users").update(values! { name: "Nama Setelah Demo" }).await?;

    app.command("demo:reset").await.assert_successful();

    app.post("/platform/login")
        .form([("email", app::demo::akun::EMAIL), ("password", app::demo::akun::SANDI)])
        .await
        .assert_redirect();

    Ok(())
}
