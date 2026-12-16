//! Handler HTTP modul chat: JSON API dan halaman web (Inertia).

pub mod halaman;
pub mod sesi;
pub mod tagihan;

use super::domain::konsumsi as konsumsi_domain;
use super::domain::sesi as sesi_domain;
use super::domain::tamu as tamu_domain;
use crate::adaptor::galat::ke_galat_framework;
use crate::kernel::galat::JenisGalat;
use crate::kernel::hasil::HasilProses;

/// Terjemahkan hasil proses modul menjadi hasil handler framework.
/// Status khusus paritas lama: relay gagal → 503, tagihan ditolak → 402,
/// kuota tamu habis → 401; selebihnya kategori galat baku.
pub fn hasil<T>(hasil: HasilProses<T>) -> laravel::Result<T> {
    match hasil {
        HasilProses::Sukses(nilai) => Ok(nilai),
        HasilProses::DenganPeringatan { nilai, .. } => Ok(nilai),
        HasilProses::Gagal(galat) => {
            let status = if galat.pesan == sesi_domain::PESAN_LAYANAN_TIDAK_TERSEDIA {
                Some(503)
            } else if galat.pesan == konsumsi_domain::PESAN_SALDO_KURANG
                || galat.pesan == konsumsi_domain::PESAN_KUOTA_HABIS
            {
                Some(402)
            } else if galat.jenis == JenisGalat::TidakBerizin && galat.pesan == tamu_domain::PESAN_KUOTA_TAMU {
                Some(401)
            } else {
                None
            };
            match status {
                Some(status) => Err(laravel::abort_with(status, galat.pesan.clone())),
                None => Err(ke_galat_framework(galat)),
            }
        }
    }
}
