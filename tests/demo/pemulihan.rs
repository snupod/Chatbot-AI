//! Command `demo:reset`: memulihkan data dari baseline.

use app::modules::akun::models::User;
use laravel::db::{self, col, values};
use laravel::model::create;
use laravel::testing::prelude::*;

use super::dukungan;

/// Perubahan setelah baseline (ubah dan tambah baris) kembali seperti semula.
#[laravel::test(app = dukungan::aplikasi_demo)]
async fn sukses_demo_reset_mengembalikan_data(app: Application) -> laravel::Result<()> {
    dukungan::hapus_baseline().await?;
    let pengguna = create!(User::factory() {
        email: "demo-reset@contoh.id",
        password: "rahasia-benar",
    })
    .await?;

    app.command("demo:persiapan").await.assert_successful();

    db::table("users")
        .filter(col("id").eq(pengguna.id))
        .update(values! { name: "Nama Setelah Demo" })
        .await?;
    create!(User::factory() {
        email: "demo-tambahan@contoh.id",
        password: "rahasia-benar",
    })
    .await?;

    app.command("demo:reset").await.assert_successful();

    app.assert_database_count("users", 1).await;
    let kembali = User::find(pengguna.id).await?.expect("pengguna baseline");
    assert_eq!(kembali.name, pengguna.name);

    Ok(())
}

/// Reset tanpa baseline ditolak dengan pesan yang menunjuk persiapan.
#[laravel::test(app = dukungan::aplikasi_demo)]
async fn gagal_demo_reset_tanpa_baseline(app: Application) -> laravel::Result<()> {
    dukungan::hapus_baseline().await?;

    app.command("demo:reset")
        .await
        .assert_failed()
        .assert_error_output_contains("demo:persiapan");

    Ok(())
}

/// `DEMO_DATABASE` yang tidak cocok dengan database aktif menutup reset.
#[laravel::test(app = dukungan::aplikasi_demo_database_lain)]
async fn gagal_demo_reset_database_bukan_demo(app: Application) -> laravel::Result<()> {
    app.command("demo:reset")
        .await
        .assert_failed()
        .assert_error_output_contains("bukan database demo");

    Ok(())
}
