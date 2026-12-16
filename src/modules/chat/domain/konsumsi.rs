//! Keputusan konsumsi satu pesan (port keputusan `consumeForMessage` lama,
//! sebagai keputusan murni atas masukan saldo/kuota/status langganan).
//!
//! Urutan lama: Pro aktif → tanpa potong saldo; kuota gratis harian belum
//! habis → klaim tanpa debit; selain itu debit biaya dari saldo; saldo
//! positif tapi kurang dari biaya → tolak; saldo nol → tolak kuota.
//! Klaim atomik dan kompensasi race adalah urusan lapisan aksi; di sini
//! hanya keputusan dan predikat saldo-negatifnya.

/// Batas pesan gratis harian bawaan (env lama `AI_FREE_DAILY_MESSAGES`).
pub const BATAS_HARIAN_BAWAAN: u64 = 20;

/// Pesan tolak saldo kurang (teks lama, status HTTP 402 di handler).
pub const PESAN_SALDO_KURANG: &str = "Saldo tidak cukup untuk perkiraan biaya pesan ini. Silakan top-up saldo.";
/// Pesan tolak kuota habis tanpa saldo (teks lama, status HTTP 402 di handler).
pub const PESAN_KUOTA_HABIS: &str =
    "Kuota harian gratis habis dan saldo tidak mencukupi. Top-up saldo atau aktifkan Pro untuk melanjutkan.";

/// Keadaan yang menentukan keputusan konsumsi satu pesan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeadaanKonsumsi {
    /// Langganan Pro aktif (`expires_at > sekarang`, status `active`).
    pub pro_aktif: bool,
    /// Pesan gratis terpakai hari ini (`user_messages` hari UTC ini).
    pub terpakai_hari_ini: u64,
    /// Batas pesan gratis harian.
    pub batas_harian: u64,
    /// Saldo saat ini dalam mikro-IDR (Σ delta ledger).
    pub saldo_mikro: i64,
}

/// Keputusan konsumsi satu pesan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeputusanKonsumsi {
    /// Pro: catat pemakaian, tanpa potong saldo, tanpa klaim kuota.
    Pro,
    /// Gratis: klaim atomik satu kuota harian, tanpa debit.
    KuotaGratis,
    /// Debit biaya dari saldo.
    DebitSaldo,
    /// Saldo positif tapi < biaya: tolak 402 (tanpa debit).
    SaldoKurang,
    /// Kuota habis dan saldo nol: tolak 402.
    KuotaHabis,
}

/// Putuskan konsumsi dari keadaan dan estimasi biaya pesan (mikro-IDR).
pub fn putuskan(keadaan: &KeadaanKonsumsi, biaya_mikro: i64) -> KeputusanKonsumsi {
    if keadaan.pro_aktif {
        return KeputusanKonsumsi::Pro;
    }
    if keadaan.terpakai_hari_ini < keadaan.batas_harian {
        return KeputusanKonsumsi::KuotaGratis;
    }
    if keadaan.saldo_mikro >= biaya_mikro {
        KeputusanKonsumsi::DebitSaldo
    } else if keadaan.saldo_mikro > 0 {
        KeputusanKonsumsi::SaldoKurang
    } else {
        KeputusanKonsumsi::KuotaHabis
    }
}

/// Predikat kompensasi race: saldo negatif pasca-debit wajib dikembalikan
/// penuh (`refund-race`) dan pesan ditolak (port invariant lama).
pub fn perlu_kompensasi(saldo_setelah_mikro: i64) -> bool {
    saldo_setelah_mikro < 0
}

/// Boleh memakai AI saat ini? Padanan `canUse` DTO usage lama:
/// Pro, atau kuota gratis tersisa, atau saldo positif.
pub fn bisa_pakai(keadaan: &KeadaanKonsumsi) -> bool {
    keadaan.pro_aktif || keadaan.terpakai_hari_ini < keadaan.batas_harian || keadaan.saldo_mikro > 0
}

/// Alasan blokir untuk DTO usage bila tidak bisa dipakai (nilai teks lama):
/// `insufficient_balance` bila saldo ≤ 0, selain itu `free_limit_reached`.
pub fn alasan_blokir(keadaan: &KeadaanKonsumsi) -> Option<&'static str> {
    if bisa_pakai(keadaan) {
        None
    } else if keadaan.saldo_mikro <= 0 {
        Some("insufficient_balance")
    } else {
        Some("free_limit_reached")
    }
}
