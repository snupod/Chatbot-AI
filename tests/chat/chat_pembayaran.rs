//! Validasi checkout produk AI di domain (port domain pembayaran LMS).

use app::kernel::galat::JenisGalat;
use app::modules::chat::domain::{JenisProdukAi, durasi_hari_ai, periksa_checkout_ai};

#[test]
fn alur_chat_pembayaran() {
    let jenis = periksa_checkout_ai("ai-pro_monthly-654321-1700000000000", "subscription", 30, 49_000)
        .expect("checkout AI valid");
    assert_eq!(jenis, JenisProdukAi::Subscription);
    assert_eq!(durasi_hari_ai(jenis, 30), 30);
}

#[test]
fn sukses_chat_pembayaran_topup() {
    let jenis = periksa_checkout_ai("ai-topup_50k-654321-1", "topup", 50_000, 25_000).expect("topup valid");
    assert_eq!(jenis, JenisProdukAi::Topup);
    // Topup tidak berdurasi; jumlah bruto yang dikreditkan sisi AI.
    assert_eq!(durasi_hari_ai(jenis, 50_000), 0);
}

#[test]
fn gagal_chat_pembayaran_awalan_salah() {
    let err = periksa_checkout_ai("lms-123-1", "subscription", 30, 49_000).unwrap_err();
    assert_eq!(err.jenis, JenisGalat::TidakValid);
    assert_eq!(err.pesan, "Order ID AI harus berawalan ai-");
}

#[test]
fn gagal_chat_pembayaran_jenis_dan_nominal() {
    let jenis = periksa_checkout_ai("ai-x-1", "lainnya", 30, 49_000).unwrap_err();
    assert_eq!(jenis.pesan, "Jenis produk AI tidak dikenal");
    let bruto = periksa_checkout_ai("ai-x-1", "topup", 10_000, -1).unwrap_err();
    assert_eq!(bruto.pesan, "Nominal pembayaran tidak boleh negatif");
    let produk = periksa_checkout_ai("ai-x-1", "topup", -5, 10_000).unwrap_err();
    assert_eq!(produk.pesan, "Nominal produk tidak boleh negatif");
}

#[test]
fn peringatan_chat_pembayaran_tanpa_peringatan() {
    // Durasi langganan negatif dijepit nol oleh domain (bukan galat).
    assert_eq!(durasi_hari_ai(JenisProdukAi::Subscription, -3), 0);
    assert!(periksa_checkout_ai("ai-1", "topup", 0, 0).is_ok());
}
