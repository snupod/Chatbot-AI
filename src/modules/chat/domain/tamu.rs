//! Kuota pesan tamu (publik) per IP: 5 pesan per 24 jam (port
//! `ai-guest.controller.ts` lama, yang dulu in-memory per proses).
//!
//! Di sini hanya kunci cache + keputusan murninya; pencacah atomiknya
//! (`increment_or_add`) ada di lapisan aksi memakai store database.

/// Maks pesan tamu per IP per jendela harian (lama: 5).
pub const MAKS_TAMU: u64 = 5;
/// Umur kunci pencacah tamu dalam detik (24 jam + margin tanggal).
pub const UMUR_KUNCI_TAMU_DTK: u64 = 25 * 3600;
/// Pesan kuota tamu habis (teks lama).
pub const PESAN_KUOTA_TAMU: &str =
    "Kuota percobaan tamu untuk perangkat ini sudah habis. Silakan masuk dengan akun Arjuna Insight.";

/// Kunci cache pencacah tamu: per IP + tanggal UTC (`ai:tamu:<ip>:<YYYY-MM-DD>`).
pub fn kunci_tamu(ip: &str, tanggal: &str) -> String {
    format!("ai:tamu:{ip}:{tanggal}")
}

/// Nilai pencacah setelah kenaikan masih dalam kuota? (mak.s. ke-5 boleh,
/// kenaikan ke-6 ditolak — port `list.length >= 5` lama).
pub fn boleh_tamu(jumlah_setelah_naik: u64) -> bool {
    jumlah_setelah_naik <= MAKS_TAMU
}
