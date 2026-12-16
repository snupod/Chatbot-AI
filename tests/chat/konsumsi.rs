//! Keputusan konsumsi billing per pesan (domain murni): matriks
//! pro/gratis/debit/402 + predikat kompensasi race.

use app::modules::chat::domain::konsumsi::{
    KeadaanKonsumsi, KeputusanKonsumsi, alasan_blokir, bisa_pakai, perlu_kompensasi, putuskan,
};

fn keadaan(pro: bool, terpakai: u64, saldo: i64) -> KeadaanKonsumsi {
    KeadaanKonsumsi {
        pro_aktif: pro,
        terpakai_hari_ini: terpakai,
        batas_harian: 20,
        saldo_mikro: saldo,
    }
}

#[test]
fn alur_chat_konsumsi() {
    // Pro menang atas semua keadaan lain (tanpa potong saldo).
    assert_eq!(putuskan(&keadaan(true, 99, 0), 1_000_000), KeputusanKonsumsi::Pro);
    // Kuota gratis tersedia → klaim tanpa debit.
    assert_eq!(
        putuskan(&keadaan(false, 0, 0), 1_000_000),
        KeputusanKonsumsi::KuotaGratis
    );
    // Kuota habis + saldo cukup → debit.
    assert_eq!(
        putuskan(&keadaan(false, 20, 5_000_000), 1_000_000),
        KeputusanKonsumsi::DebitSaldo
    );
}

#[test]
fn sukses_chat_konsumsi_batas() {
    // Slot gratis terakhir (terpakai = batas-1) masih gratis.
    assert_eq!(
        putuskan(&keadaan(false, 19, 0), 1_000_000),
        KeputusanKonsumsi::KuotaGratis
    );
    // Saldo persis sebesar biaya → debit (port `balance >= cost`).
    assert_eq!(
        putuskan(&keadaan(false, 20, 1_000_000), 1_000_000),
        KeputusanKonsumsi::DebitSaldo
    );
    // Biaya nol dengan saldo nol di luar kuota → debit nol (port lama).
    assert_eq!(putuskan(&keadaan(false, 20, 0), 0), KeputusanKonsumsi::DebitSaldo);
}

#[test]
fn gagal_chat_konsumsi_saldo_kurang() {
    // Saldo positif tapi kurang dari biaya → tolak 402 tanpa debit.
    assert_eq!(
        putuskan(&keadaan(false, 20, 999_999), 1_000_000),
        KeputusanKonsumsi::SaldoKurang
    );
    assert_eq!(
        putuskan(&keadaan(false, 20, 1), 1_000_000),
        KeputusanKonsumsi::SaldoKurang
    );
}

#[test]
fn gagal_chat_konsumsi_kuota_habis() {
    // Kuota habis dan saldo nol → tolak 402 kuota.
    assert_eq!(
        putuskan(&keadaan(false, 20, 0), 1_000_000),
        KeputusanKonsumsi::KuotaHabis
    );
    assert_eq!(
        putuskan(&keadaan(false, 25, -5), 1_000_000),
        KeputusanKonsumsi::KuotaHabis
    );
}

#[test]
fn peringatan_chat_konsumsi_tanpa_peringatan() {
    // canUse/alasan blokir DTO usage lama.
    assert!(bisa_pakai(&keadaan(true, 99, 0)));
    assert!(bisa_pakai(&keadaan(false, 0, 0)));
    assert!(bisa_pakai(&keadaan(false, 20, 1)));
    assert!(!bisa_pakai(&keadaan(false, 20, 0)));
    assert_eq!(alasan_blokir(&keadaan(false, 20, 0)), Some("insufficient_balance"));
    assert_eq!(alasan_blokir(&keadaan(true, 99, 0)), None);
    // Kompensasi race hanya bila saldo pasca-debit negatif.
    assert!(perlu_kompensasi(-1));
    assert!(!perlu_kompensasi(0));
    assert!(!perlu_kompensasi(1_000_000));
}
