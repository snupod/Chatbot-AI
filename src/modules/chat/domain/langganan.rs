//! Aturan langganan Pro AI: keaktifan dan perpanjangan idempoten per order
//! (port `extendProSubscription` lama).

use jiff::{Timestamp, ToSpan};

/// Status langganan aktif (teks kolom `status`).
pub const STATUS_AKTIF: &str = "active";

/// Pro aktif bila status `active` dan belum kedaluwarsa pada `sekarang`
/// (batas tepat = tidak aktif, port kondisi lama `expiresAt > now`).
pub fn pro_aktif(status: &str, berakhir: Timestamp, sekarang: Timestamp) -> bool {
    status == STATUS_AKTIF && berakhir > sekarang
}

/// Hasil perhitungan perpanjangan satu order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Perpanjangan {
    /// Awal masa berlaku baru (dipertahankan bila langganan lama masih jalan).
    pub mulai: Timestamp,
    /// Akhir masa berlaku baru: `max(berakhir_lama, sekarang) + durasi`.
    pub berakhir: Timestamp,
}

/// Hitung perpanjangan untuk satu `order_id` yang sudah lunas.
///
/// Idempoten: `order_sudah_diterapkan` (orderId ada di daftar terapan di
/// DB) menghasilkan `None` — pemanggil tidak mengubah apa pun. Bila belum:
/// mulai = mulai lama bila masih berlaku, selain itu `sekarang`;
/// berakhir = `max(berakhir lama, sekarang) + durasi_hari`.
pub fn hitung_perpanjangan(
    sekarang: Timestamp,
    mulai_lama: Option<Timestamp>,
    berakhir_lama: Option<Timestamp>,
    durasi_hari: i32,
    order_sudah_diterapkan: bool,
) -> Option<Perpanjangan> {
    if order_sudah_diterapkan {
        return None;
    }
    let masih_berlaku = berakhir_lama.is_some_and(|berakhir| berakhir > sekarang);
    let mulai = if masih_berlaku {
        mulai_lama.unwrap_or(sekarang)
    } else {
        sekarang
    };
    let dasar = berakhir_lama.map(|b| b.max(sekarang)).unwrap_or(sekarang);
    // jiff Timestamp tidak mendukung unit kalender (hari/bulan) pada Span;
    // durasi hari sebagai jam eksak identik dengan penambahan ms lama
    // (`days * 86_400_000`).
    Some(Perpanjangan {
        mulai,
        berakhir: dasar + (i64::from(durasi_hari) * 24).hours(),
    })
}

/// Tanggal hari UTC (`YYYY-MM-DD`) untuk kunci pemakaian harian dan kuota tamu.
/// Paritas lama (`toISOString().slice(0,10)` = UTC), bukan zona aplikasi kernel.
pub fn tanggal_hari_ini(sekarang: Timestamp) -> jiff::civil::Date {
    sekarang
        .in_tz("UTC")
        .map(|zoned| zoned.date())
        .unwrap_or_else(|_| jiff::civil::date(1970, 1, 1))
}
