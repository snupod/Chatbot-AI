//! Helper suite performa (`tests/performa/`, `#[ignore]`, release terpisah):
//! anggaran waktu longgar lewat [`periksa`] dan hitungan kueri eksak lewat
//! [`PenghitungKueri`] + [`kueri_konstan`] sebagai penjaga anti N+1.
//! Latensi mesin dev lokal berisik, jadi anggaran waktu sengaja longgar;
//! hitungan kueri adalah asersi kerasnya.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use laravel::db;

/// Cetak hasil ukur lalu gagalkan bila `terpakai` melewati `batas` untuk `nama`.
pub fn periksa(nama: &str, batas: Duration, terpakai: Duration) {
    eprintln!("[performa] {nama}: {terpakai:?} (anggaran {batas:?})");
    assert!(
        terpakai <= batas,
        "performa {nama}: {terpakai:?} melebihi anggaran {batas:?}"
    );
}

/// Failkan bila jumlah kueri jalur data kecil dan besar tidak sama persis.
pub fn kueri_konstan(nama: &str, kecil: usize, besar: usize) {
    eprintln!("[performa] {nama}: kueri data kecil={kecil}, besar={besar}");
    assert_eq!(
        kecil, besar,
        "performa {nama}: jumlah kueri harus konstan (kecil={kecil}, besar={besar})"
    );
}

/// Penghitung kueri DB lewat `db::listen` framework. Panggil [`Self::mulai`]
/// di dalam test aplikasi (`#[laravel::test]` ber-`Application`), lalu
/// [`Self::reset`] sebelum bagian yang diukur.
pub struct PenghitungKueri {
    kueri: Arc<Mutex<Vec<String>>>,
}

impl PenghitungKueri {
    /// Daftarkan listener pencatat SQL pada aplikasi test yang sedang berjalan.
    pub fn mulai() -> Self {
        let kueri: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let tercatat = Arc::clone(&kueri);
        db::listen(move |info| {
            tercatat
                .lock()
                .expect("mutex penghitung kueri terkunci ganda")
                .push(info.sql.clone());
        });
        Self { kueri }
    }

    /// Jumlah kueri tercatat sejak [`Self::mulai`] atau [`Self::reset`] terakhir.
    pub fn jumlah(&self) -> usize {
        self.kueri.lock().expect("mutex penghitung kueri terkunci ganda").len()
    }

    /// Kosongkan catatan; dipakai sebelum tiap pengukuran.
    pub fn reset(&self) {
        self.kueri
            .lock()
            .expect("mutex penghitung kueri terkunci ganda")
            .clear();
    }

    /// Salinan SQL tercatat, untuk pesan gagal yang bisa ditindaklanjuti.
    pub fn daftar_sql(&self) -> Vec<String> {
        self.kueri
            .lock()
            .expect("mutex penghitung kueri terkunci ganda")
            .clone()
    }
}
