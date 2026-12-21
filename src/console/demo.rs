//! Command `demo:persiapan`, `demo:akun`, dan `demo:reset`: membungkus aksi modul [`crate::demo`].

use laravel::console::{Console, command};

/// Simpan keadaan database demo sekarang sebagai baseline yang dipulihkan saat logout.
#[command("demo:persiapan")]
pub async fn persiapan(
    /// Buat ulang baseline meskipun sudah ada.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let jumlah = crate::demo::siapkan(force).await?;

    console.success(format!("Baseline demo tersimpan untuk {jumlah} tabel."));

    Ok(())
}

/// Siapkan akun admin demo dan contoh percakapan supaya aplikasi yang dipulihkan langsung terisi.
#[command("demo:akun")]
pub async fn akun(console: &mut Console) -> laravel::Result<()> {
    crate::demo::akun::siapkan().await?;

    console.success(format!(
        "Akun demo siap: {} dengan sandi {}.",
        crate::demo::akun::EMAIL,
        crate::demo::akun::SANDI
    ));

    Ok(())
}

/// Pulihkan database demo ke baseline: data kembali seperti keadaan awal.
#[command("demo:reset")]
pub async fn reset(console: &mut Console) -> laravel::Result<()> {
    crate::demo::pulihkan().await?;

    console.success("Data demo dikembalikan ke keadaan awal.");

    Ok(())
}
