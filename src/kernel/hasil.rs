//! Hasil sebuah proses bisnis. Satu bentuk untuk semua proses; lapisan handler menerjemahkannya
//! menjadi respons.

use super::galat::Galat;

/// Hasil proses: sukses, sukses dengan peringatan, atau gagal.
#[derive(Debug, PartialEq)]
pub enum HasilProses<T> {
    Sukses(T),
    /// Berhasil, tetapi ada peringatan yang harus sampai ke pengguna.
    DenganPeringatan {
        nilai: T,
        peringatan: Vec<Peringatan>,
    },
    Gagal(Galat),
}

/// Peringatan yang menyertai keberhasilan sebuah proses, misalnya stok di bawah minimum.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peringatan {
    /// Kode tetap untuk dikenali tampilan, misalnya `stok_menipis`.
    pub kode: &'static str,
    pub pesan: String,
}

/// Fungsi yang mengembalikan `Result` boleh dipakai dengan `?` di dalam fungsi yang
/// mengembalikan [`HasilProses`].
impl<T, E: Into<Galat>> From<Result<T, E>> for HasilProses<T> {
    fn from(hasil: Result<T, E>) -> Self {
        match hasil {
            Ok(nilai) => Self::Sukses(nilai),
            Err(galat) => Self::Gagal(galat.into()),
        }
    }
}
