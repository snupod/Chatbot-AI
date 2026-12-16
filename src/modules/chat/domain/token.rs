//! Estimasi token dan biaya pesan (port `estimateTokenBreakdown` + `costFor` lama).
//!
//! Uang di domain adalah **mikro-IDR** (`i64`, 1 IDR = 1_000_000 mikro) —
//! persis presisi pembulatan 6 desimal layanan lama. Dengan tarif per 1M
//! token bulat (IDR), biaya mikro = Σ token_i × tarif_i secara eksak, tanpa
//! floating point.

/// Overhead token per lampiran pada estimasi lama.
pub const TOKEN_PER_LAMPIRAN: u64 = 150;

/// Rincian token satu pesan (padanan `TokenBreakdown` lama).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RincianToken {
    pub input: u64,
    pub output: u64,
    pub cache: u64,
}

impl RincianToken {
    /// Total token (input+output+cache).
    pub fn total(&self) -> u64 {
        self.input + self.output + self.cache
    }
}

/// Tarif per 1.000.000 token dalam IDR bulat (dari pengaturan harga).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TarifToken {
    pub input_per_1m: i64,
    pub output_per_1m: i64,
    pub cache_per_1m: i64,
}

/// Estimasi rincian token persis cara lama: input dari panjang prompt +
/// 150/lampiran (ceil per 4); output dari panjang balasan bila ada, selain
/// itu 80% input dibatasi 32..=1024; cache selalu 0.
/// Deviasi kecil: panjang dihitung per bytea teks (lama per unit UTF-16 JS);
/// untuk ASCII identik, untuk multi-byte sedikit lebih besar.
pub fn estimasi_token(teks: &str, jumlah_lampiran: u64, balasan: Option<&str>) -> RincianToken {
    let input = ((teks.len() as u64 + jumlah_lampiran * TOKEN_PER_LAMPIRAN) as f64 / 4.0)
        .ceil()
        .max(1.0) as u64;
    let output = match balasan {
        Some(balasan) if !balasan.is_empty() => (((balasan.len() as f64) / 4.0).ceil()).max(1.0) as u64,
        _ => ((input as f64) * 0.8).ceil().clamp(32.0, 1024.0) as u64,
    };
    RincianToken {
        input,
        output,
        cache: 0,
    }
}

/// Biaya satu pesan dalam mikro-IDR dari rincian dan tarif settings.
/// Eksak: `Σ token × tarif per 1M (IDR)` == biaya IDR × 1_000_000.
pub fn biaya_mikro(rincian: &RincianToken, tarif: &TarifToken) -> i64 {
    rincian.input as i64 * tarif.input_per_1m
        + rincian.output as i64 * tarif.output_per_1m
        + rincian.cache as i64 * tarif.cache_per_1m
}

/// Mikro-IDR ke rupiah desimal untuk DTO respons (padanan angka lama).
pub fn mikro_ke_rupiah(mikro: i64) -> f64 {
    mikro as f64 / 1_000_000.0
}

/// Rupiah bulat ke mikro-IDR (pembelian top-up selalu bulat).
pub fn rupiah_ke_mikro(rupiah: i64) -> i64 {
    rupiah * 1_000_000
}
