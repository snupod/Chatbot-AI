/// Kategori test wajib untuk setiap proses. Nama fungsi test-nya `<kategori>_<id proses>`, atau
/// `<kategori>_<id proses>_<sebab>` bila satu kategori memerlukan lebih dari satu test.
pub const KATEGORI: [&str; 5] = ["alur", "sukses", "gagal", "peringatan", "performa"];

/// Status proses di `TUGAS.md`. `Selesai` hanya sah bila seluruh [`KATEGORI`] test sudah lulus.
pub const STATUS: [&str; 5] = ["Belum", "Berjalan", "Uji", "Selesai", "Terblokir"];

/// Satu proses bisnis yang terdaftar untuk diuji di seluruh [`KATEGORI`].
pub struct Proses {
    /// Pengenal unik, berawalan nama modul, misalnya `katalog_kursus_simpan`.
    ///
    /// Id tidak boleh menjadi awalan id proses lain di batas garis bawah, supaya nama fungsi test
    /// hanya merujuk satu proses.
    pub id: &'static str,
    /// Nama proses yang terbaca manusia, misalnya `Simpan kursus`.
    pub nama: &'static str,
}
