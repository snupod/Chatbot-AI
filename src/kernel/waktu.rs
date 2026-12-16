//! Waktu aplikasi: zona waktu dan perhitungan tanggal.
//!
//! Modul ini Rust murni dan hanya bergantung pada crate `jiff`, yaitu sumber tipe waktu yang juga
//! dipakai framework. Waktu "sekarang" selalu diberikan oleh pemanggil, supaya logika tanggal bisa
//! diuji tanpa aplikasi dan tidak terikat API framework. Penyimpanan tetap dalam UTC.

use jiff::{Timestamp, ZonedDateTime, civil::Date};

/// Zona waktu untuk semua perhitungan tanggal.
pub const ZONA_WAKTU: &str = "Asia/Jakarta";

/// Waktu setempat di zona aplikasi pada suatu saat UTC.
pub fn setempat(utc: Timestamp) -> Result<ZonedDateTime, jiff::Error> {
    utc.in_tz(ZONA_WAKTU)
}

/// Tanggal kalender di zona aplikasi pada suatu saat UTC.
pub fn tanggal(utc: Timestamp) -> Result<Date, jiff::Error> {
    Ok(setempat(utc)?.date())
}

/// Tengah malam awal bulan kalender (di zona aplikasi) yang memuat `utc`, sebagai waktu UTC.
pub fn awal_bulan(utc: Timestamp) -> Result<Timestamp, jiff::Error> {
    Ok(setempat(utc)?.first_of_month()?.start_of_day()?.timestamp())
}

#[cfg(test)]
mod tests {
    use super::{awal_bulan, tanggal};
    use jiff::Timestamp;

    fn saat(teks: &str) -> Timestamp {
        teks.parse().expect("cap waktu uji valid")
    }

    #[test]
    fn tanggal_memakai_zona_waktu_aplikasi() {
        // 17:30 UTC = 00:30 hari berikutnya di Asia/Jakarta.
        assert_eq!(
            tanggal(saat("2026-01-15T17:30:00Z")).expect("tanggal terhitung"),
            "2026-01-16".parse().expect("tanggal valid")
        );
    }

    #[test]
    fn awal_bulan_memulai_bulan_kalender_setempat() {
        assert_eq!(
            awal_bulan(saat("2026-01-15T17:30:00Z")).expect("awal bulan terhitung"),
            saat("2025-12-31T17:00:00Z")
        );
    }
}
