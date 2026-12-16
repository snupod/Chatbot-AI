//! Produk dan harga AI (port sanitasi `ai-billing.service.ts` lama):
//! paket top-up dan paket langganan dari pengaturan harga, pajak langganan,
//! serta top-up custom.
//!
//! Produk hanya dari tabel pengaturan harga DB. Fallback env lama
//! (`AI_TOKEN_PACKS_JSON` / harga pro dari config) sengaja dibuang per
//! keputusan migrasi — lihat CATATAN modul ai.

use crate::kernel::galat::{Galat, JenisGalat};

/// Id produk top-up nominal bebas (teks lama).
pub const ID_TOPUP_CUSTOM: &str = "topup_custom";

/// Paket top-up saldo (port `AiTopupProduct` lama).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProdukTopup {
    pub id: String,
    pub label: String,
    /// Nominal saldo (IDR) yang ditambahkan.
    pub amount: i64,
    /// Harga bayar (IDR).
    pub price: i64,
}

/// Paket langganan Pro (port `AiSubscriptionPlan` lama).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProdukLangganan {
    pub id: String,
    pub label: String,
    /// Harga subtotal sebelum pajak (IDR).
    pub price: i64,
    /// Durasi langganan (hari).
    pub duration_days: i64,
    /// Harga sebelum diskon (IDR), untuk tampilan coret.
    pub original_price: Option<i64>,
    /// Label diskon/promo.
    pub discount_label: Option<String>,
}

/// Paket top-up bawaan lama bila daftar kosong/tak valid semua.
pub fn bawaan_topup() -> Vec<ProdukTopup> {
    vec![
        ProdukTopup {
            id: "topup_25k".to_owned(),
            label: "Top-up Rp25.000".to_owned(),
            amount: 25_000,
            price: 25_000,
        },
        ProdukTopup {
            id: "topup_50k".to_owned(),
            label: "Top-up Rp50.000".to_owned(),
            amount: 50_000,
            price: 50_000,
        },
        ProdukTopup {
            id: "topup_100k".to_owned(),
            label: "Top-up Rp100.000".to_owned(),
            amount: 100_000,
            price: 100_000,
        },
    ]
}

/// Sanitasi daftar top-up persis lama: buang id kosong / nominal ≤ 0;
/// daftar kosong hasil sanitasi jatuh ke bawaan.
pub fn sanitasi_topup(daftar: Vec<ProdukTopup>) -> Vec<ProdukTopup> {
    let bersih: Vec<ProdukTopup> = daftar
        .into_iter()
        .map(|p| ProdukTopup {
            id: p.id.trim().to_owned(),
            label: {
                let label = p.label.trim().to_owned();
                if label.is_empty() {
                    p.id.trim().to_owned()
                } else {
                    label
                }
            },
            amount: p.amount.max(0),
            price: p.price.max(0),
        })
        .filter(|p| !p.id.is_empty() && p.amount > 0 && p.price > 0)
        .collect();
    if bersih.is_empty() { bawaan_topup() } else { bersih }
}

/// Sanitasi daftar paket langganan persis lama: durasi ≥ 1 hari, harga > 0,
/// id/label terpotong; label diskon dibatasi 60 karakter.
pub fn sanitasi_langganan(daftar: Vec<ProdukLangganan>) -> Vec<ProdukLangganan> {
    daftar
        .into_iter()
        .map(|p| {
            let id = p.id.trim().to_owned();
            ProdukLangganan {
                label: {
                    let label = p.label.trim().to_owned();
                    if label.is_empty() { id.clone() } else { label }
                },
                duration_days: p.duration_days.max(1),
                price: p.price.max(0),
                original_price: p.original_price.map(|o| o.max(0)),
                discount_label: p
                    .discount_label
                    .map(|d| d.trim().chars().take(60).collect())
                    .filter(|d: &String| !d.is_empty()),
                id,
            }
        })
        .filter(|p| !p.id.is_empty() && p.duration_days > 0 && p.price > 0)
        .collect()
}

/// Pajak satu paket langganan: `(subtotal, pajak, total)` dengan
/// `pajak = round(subtotal × persen / 100)` (port `listProducts` lama).
pub fn hitung_pajak(subtotal: i64, persen_pajak: f64) -> (i64, i64, i64) {
    let subtotal = subtotal.max(0);
    let pajak = (subtotal as f64 * (persen_pajak.max(0.0) / 100.0)).round() as i64;
    (subtotal, pajak, subtotal + pajak)
}

/// Format nominal rupiah gaya id-ID untuk label top-up custom lama:
/// ribuan dipisah titik, tanpa desimal (`Rp25.000`).
pub fn format_rupiah(nominal: i64) -> String {
    let negatif = nominal < 0;
    let mut sisa = nominal.unsigned_abs().to_string();
    let mut terbalik = String::new();
    while sisa.len() > 3 {
        let (depan, belakang) = sisa.split_at(sisa.len() - 3);
        terbalik = format!(".{belakang}{terbalik}");
        sisa = depan.to_owned();
    }
    format!("{}Rp{sisa}{terbalik}", if negatif { "-" } else { "" })
}

/// Label produk top-up custom (port `Top-up saldo <format>` lama).
pub fn label_topup_custom(nominal: i64) -> String {
    format!("Top-up saldo {}", format_rupiah(nominal))
}

/// Validasi nominal top-up custom terhadap minimum pengaturan
/// (pesan-pesan galat lama).
pub fn validasi_topup_custom(nominal: i64, minimum: i64, mata_uang: &str) -> Result<(), Galat> {
    if nominal <= 0 {
        return Err(Galat::baru(JenisGalat::TidakValid, "Nominal top-up tidak valid"));
    }
    if nominal < minimum {
        return Err(Galat::baru(
            JenisGalat::TidakValid,
            format!("Nominal minimum top-up adalah {minimum} {mata_uang}"),
        ));
    }
    Ok(())
}
