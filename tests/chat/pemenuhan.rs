//! Perpanjangan langganan idempoten (domain murni): `max(expires,now)+durasi`.

use jiff::Timestamp;

use app::modules::chat::domain::langganan::{hitung_perpanjangan, pro_aktif, tanggal_hari_ini};

fn saat(teks: &str) -> Timestamp {
    teks.parse().expect("cap waktu uji valid")
}

#[test]
fn alur_chat_pemenuhan() {
    let sekarang = saat("2026-12-16T10:00:00Z");
    let hasil = hitung_perpanjangan(sekarang, None, None, 30, false).expect("perpanjangan baru");
    assert_eq!(hasil.mulai, sekarang);
    assert_eq!(hasil.berakhir, saat("2027-01-15T10:00:00Z"));
}

#[test]
fn sukses_chat_pemenuhan_masih_berlaku() {
    let sekarang = saat("2026-12-16T10:00:00Z");
    let mulai_lama = saat("2026-12-01T00:00:00Z");
    let berakhir_lama = saat("2026-12-31T00:00:00Z");
    let hasil = hitung_perpanjangan(sekarang, Some(mulai_lama), Some(berakhir_lama), 30, false)
        .expect("perpanjangan dari masa berlaku lama");
    // Mulai dipertahankan; berakhir = berakhir lama + 30 hari.
    assert_eq!(hasil.mulai, mulai_lama);
    assert_eq!(hasil.berakhir, saat("2027-01-30T00:00:00Z"));
}

#[test]
fn sukses_chat_pemenuhan_sudah_kedaluwarsa() {
    let sekarang = saat("2026-12-16T10:00:00Z");
    let berakhir_lama = saat("2026-12-01T00:00:00Z");
    let hasil = hitung_perpanjangan(
        sekarang,
        Some(saat("2026-11-01T00:00:00Z")),
        Some(berakhir_lama),
        365,
        false,
    )
    .expect("perpanjangan dari sekarang");
    assert_eq!(hasil.mulai, sekarang);
    assert_eq!(hasil.berakhir, saat("2027-12-16T10:00:00Z"));
}

#[test]
fn gagal_chat_pemenuhan_sudah_terapan() {
    // Idempoten: orderId yang sudah diterapkan tidak memperpanjang lagi.
    let sekarang = saat("2026-12-16T10:00:00Z");
    assert_eq!(hitung_perpanjangan(sekarang, None, None, 30, true), None);
    // Status non-aktif / tepat kedaluwarsa bukan Pro.
    assert!(!pro_aktif("expired", saat("2027-01-01T00:00:00Z"), sekarang));
    assert!(!pro_aktif("active", sekarang, sekarang));
    assert!(pro_aktif("active", saat("2026-12-16T10:00:01Z"), sekarang));
}

#[test]
fn peringatan_chat_pemenuhan_tanpa_peringatan() {
    // Kunci harian memakai UTC (paritas lama), bukan zona aplikasi:
    // 17:30 UTC tetap tanggal yang sama (Jakarta sudah hari berikutnya).
    let tanggal = tanggal_hari_ini(saat("2026-01-15T17:30:00Z"));
    assert_eq!(tanggal.to_string(), "2026-01-15");
}
