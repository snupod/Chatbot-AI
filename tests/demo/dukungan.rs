//! Pembantu test mode demo: aplikasi dengan `DEMO_MODE` menyala dan nama database uji.

use laravel::db::{self, AssertSqlSafe};
use laravel::testing::prelude::*;

/// Aplikasi uji dengan mode demo menyala dan `DEMO_DATABASE` menunjuk database uji.
pub fn aplikasi_demo() -> Application {
    aplikasi_demo_dengan(&database_uji())
}

/// Aplikasi uji dengan `DEMO_DATABASE` diisi `nama` apa adanya.
pub fn aplikasi_demo_dengan(nama: &str) -> Application {
    app::testing::configure()
        .with_env("DEMO_MODE", "true")
        .with_env("DEMO_DATABASE", nama)
        .create()
}

/// Aplikasi uji yang `DEMO_DATABASE`-nya sengaja tidak cocok dengan database aktif.
pub fn aplikasi_demo_database_lain() -> Application {
    aplikasi_demo_dengan("bukan_database_demo")
}

/// Nama database dasar dari `DATABASE_URL` (lingkungan, `.env.testing`, atau `.env`).
/// Salinan database test paralel menambahkan akhiran `_<angka>`.
fn database_uji() -> String {
    let url = std::env::var("DATABASE_URL")
        .ok()
        .or_else(|| dari_berkas(".env.testing"))
        .or_else(|| dari_berkas(".env"))
        .unwrap_or_default();

    url.split('?')
        .next()
        .unwrap_or_default()
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// Nilai `DATABASE_URL` pada berkas env di akar proyek.
fn dari_berkas(nama: &str) -> Option<String> {
    let isi = std::fs::read_to_string(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), nama)).ok()?;

    isi.lines()
        .filter_map(|baris| baris.split_once('='))
        .find(|(kunci, _)| kunci.trim() == "DATABASE_URL")
        .map(|(_, nilai)| nilai.trim().trim_matches('"').to_owned())
}

/// Hapus seluruh tabel baseline supaya test mulai dari keadaan "belum disiapkan".
pub async fn hapus_baseline() -> laravel::Result<()> {
    let baris = db::query!(
        "SELECT table_name AS nama FROM information_schema.tables \
         WHERE table_schema = DATABASE() AND table_name LIKE 'demo_baseline_%'"
    )
    .select()
    .await?;

    let mut sql = String::new();
    for baris in baris {
        let nama: String = baris.try_get("nama")?;
        sql.push_str(&format!("DROP TABLE IF EXISTS `{nama}`;"));
    }

    if !sql.is_empty() {
        db::default_connection()?.query(AssertSqlSafe(sql)).unprepared().await?;
    }

    Ok(())
}
