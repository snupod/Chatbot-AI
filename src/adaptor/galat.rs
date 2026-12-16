use crate::kernel::galat::{Galat, JenisGalat};

/// Terjemahkan kegagalan inti menjadi galat framework, dengan status HTTP yang sesuai kategorinya.
/// Pesan tetap terlihat oleh klien karena kegagalan ini memang ditujukan kepadanya.
pub fn ke_galat_framework(galat: Galat) -> laravel::Error {
    laravel::abort_with(status(galat.jenis), galat.pesan)
}

/// Kegagalan framework menjadi kegagalan inti berkategori sistem.
pub fn dari_galat_framework(galat: laravel::Error) -> Galat {
    Galat::baru(JenisGalat::Sistem, galat.to_string())
}

/// Status HTTP untuk tiap kategori kegagalan.
fn status(jenis: JenisGalat) -> u16 {
    match jenis {
        JenisGalat::TidakValid | JenisGalat::AturanBisnis => 422,
        JenisGalat::TidakBerizin => 403,
        JenisGalat::TidakAda => 404,
        JenisGalat::Konflik | JenisGalat::KunciSibuk => 409,
        JenisGalat::Sistem => 500,
    }
}
