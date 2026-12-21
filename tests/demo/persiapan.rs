//! Command `demo:persiapan`: menyalin keadaan database menjadi baseline.

use laravel::db;
use laravel::testing::prelude::*;

use super::dukungan;

/// Baseline menyalin isi tabel: jumlah baris `migrations` sama di salinannya.
#[laravel::test(app = dukungan::aplikasi_demo)]
async fn sukses_demo_persiapan_menyalin_tabel(app: Application) -> laravel::Result<()> {
    dukungan::hapus_baseline().await?;

    let sebelum: i64 = db::query!("SELECT COUNT(*) AS jumlah FROM migrations")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert!(sebelum > 0);

    app.command("demo:persiapan").await.assert_successful();

    let sesudah: i64 = db::query!("SELECT COUNT(*) AS jumlah FROM demo_baseline_migrations")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    assert_eq!(sebelum, sesudah);

    Ok(())
}

/// Persiapan kedua tanpa `--force` ditolak; dengan `--force` boleh.
#[laravel::test(app = dukungan::aplikasi_demo)]
async fn gagal_demo_persiapan_sudah_ada(app: Application) -> laravel::Result<()> {
    dukungan::hapus_baseline().await?;

    app.command("demo:persiapan").await.assert_successful();
    app.command("demo:persiapan")
        .await
        .assert_failed()
        .assert_error_output_contains("sudah ada");
    app.command("demo:persiapan --force").await.assert_successful();

    Ok(())
}

/// Tanpa `DEMO_MODE`, perintah menolak menyalin apa pun.
#[laravel::test]
async fn gagal_demo_persiapan_mode_mati(app: Application) -> laravel::Result<()> {
    app.command("demo:persiapan")
        .await
        .assert_failed()
        .assert_error_output_contains("DEMO_MODE");

    Ok(())
}
