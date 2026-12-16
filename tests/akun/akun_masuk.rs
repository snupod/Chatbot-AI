//! Proses `akun_masuk` — keputusan masuk setelah kredensial diperiksa (domain).

use app::modules::akun::domain::akun::{KeputusanMasuk, keputusan_masuk};

#[test]
fn alur_akun_masuk() {
    assert_eq!(keputusan_masuk(true, true), KeputusanMasuk::Boleh);
}

#[test]
fn sukses_akun_masuk() {
    assert_eq!(keputusan_masuk(true, true), KeputusanMasuk::Boleh);
}

#[test]
fn gagal_akun_masuk_sandi_salah() {
    assert_eq!(keputusan_masuk(false, true), KeputusanMasuk::KredensialSalah);
}

#[test]
fn gagal_akun_masuk_akun_nonaktif() {
    assert_eq!(keputusan_masuk(true, false), KeputusanMasuk::AkunNonaktif);
}

#[test]
fn peringatan_akun_masuk_sandi_salah_akun_nonaktif() {
    // Sandi salah pada akun nonaktif dilaporkan sebagai kredensial salah:
    // status nonaktif tidak terungkap kepada penebak sandi.
    assert_eq!(keputusan_masuk(false, false), KeputusanMasuk::KredensialSalah);
}
