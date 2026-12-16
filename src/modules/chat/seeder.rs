//! Seeder modul chat: pengaturan harga bawaan + 3 paket top-up lama.
//! `muat_pengaturan` membuat baris `default` + produk bawaan bila belum ada,
//! jadi seeder cukup memicunya sekali — aman dijalankan ulang.

use crate::kernel::hasil::HasilProses;

use super::actions::daftar_produk;

/// Pastikan pengaturan harga bawaan ada. Dipanggil oleh seeder utama aplikasi.
pub async fn jalan() -> laravel::Result<()> {
    match daftar_produk().await {
        HasilProses::Sukses(_) | HasilProses::DenganPeringatan { .. } => Ok(()),
        HasilProses::Gagal(galat) => {
            tracing::warn!(error = %galat, "seed harga AI gagal");
            Ok(())
        }
    }
}
