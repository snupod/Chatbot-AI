//! Jenis kegagalan proses. Murni: penerjemahannya ke respons HTTP atau pesan flash ada di lapisan
//! luar, jadi logika inti tidak bergantung pada framework.

use std::fmt;

/// Kategori kegagalan sebuah proses, dilihat dari akibatnya bagi pengguna.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JenisGalat {
    /// Masukan tidak memenuhi aturan.
    TidakValid,
    /// Pengguna tidak berizin.
    TidakBerizin,
    /// Aturan bisnis dilanggar, misalnya stok tidak cukup.
    AturanBisnis,
    /// Data yang dimaksud tidak ada.
    TidakAda,
    /// Data sudah ada atau sedang dipakai bagian lain.
    Konflik,
    /// Kunci atomik sedang dipegang proses lain.
    KunciSibuk,
    /// Kegagalan di luar kendali pengguna.
    Sistem,
}

/// Satu kegagalan beserta kategori dan pesan yang terbaca pengguna.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Galat {
    pub jenis: JenisGalat,
    pub pesan: String,
}

impl Galat {
    pub fn baru(jenis: JenisGalat, pesan: impl Into<String>) -> Self {
        Self {
            jenis,
            pesan: pesan.into(),
        }
    }
}

impl fmt::Display for Galat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.pesan)
    }
}

impl std::error::Error for Galat {}
