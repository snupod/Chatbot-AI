//! Kasus pakai modul chat: sesi & pesan AI (relay ke layanan AI eksternal per
//! tool), pesan tamu publik, billing (usage, produk, harga, checkout), serta
//! order & pembayaran AI (Midtrans Snap/mock, webhook, pemenuhan, invoice).
//!
//! Relay: jawaban 100% dari layanan AI eksternal (URL endpoint lengkap +
//! API key per tool dari env). Layanan gagal/belum diisi → galat 503 dan
//! TIDAK ada konsumsi billing; konsumsi selalu SETELAH jawaban sukses
//! (port `ai-workspace.service.ts` + `ai-billing.service.ts` lama).
//!
//! Order AI sendiri (baris pesanan, webhook, settlement, invoice) milik
//! modul ini juga (bagian "Order & pembayaran AI" di bawah); checkout
//! menyelesaikan produk lalu memanggil `mulai_checkout_ai` di berkas ini.

use std::collections::HashMap;
use std::time::Duration;

use laravel::db::{Json, col, values};
use laravel::http::client;
use laravel::mail::{self, Attachment, Message};
use laravel::model::{create, update};
use serde::Serialize;
use serde_json::{Value, json};

use super::domain::harga as harga_domain;
use super::domain::konsumsi as konsumsi_domain;
use super::domain::langganan as langganan_domain;
use super::domain::sesi as sesi_domain;
use super::domain::tamu as tamu_domain;
use super::domain::token::{RincianToken, TarifToken, biaya_mikro, estimasi_token, mikro_ke_rupiah, rupiah_ke_mikro};
use super::domain::{
    DataInvoicePdf, FaktaNotifikasi, JenisProdukAi, LEASE_EMAIL_MENIT, LEASE_PEMENUHAN_MENIT, StatusBayar,
    ULANG_EMAIL_DETIK, boleh_klaim_email, boleh_klaim_pemenuhan, boleh_transisi, durasi_hari_ai, format_rupiah,
    nominal_cocok, nomor_invoice, periksa_checkout_ai, petakan_status, render_pdf, verifikasi_tanda_tangan,
    waktu_epoch,
};
use super::models::{
    AiCreditLedger, AiMessage, AiPricingSettings, AiSession, AiSubscription, AiSubscriptionPlan, AiTopupProduct,
    AiUsageDaily, AlasanLedger, Invoice, Lampiran, Order, PeranPesan, PlanLangganan, StatusLangganan, ToolAi,
};
use crate::adaptor::galat::dari_galat_framework;
use crate::adaptor::waktu::sekarang;
use crate::config::ai::Ai;
use crate::config::pembayaran::Pembayaran;
use crate::kernel::galat::{Galat, JenisGalat};
use crate::kernel::hasil::HasilProses;
use crate::modules::akun::domain::akun::PERAN_ADMIN;
use crate::modules::akun::models::User;

fn sistem(e: laravel::Error) -> Galat {
    dari_galat_framework(e)
}

fn gagal<T>(galat: Galat) -> HasilProses<T> {
    HasilProses::Gagal(galat)
}

/// Batas pesan gratis harian dari section config `Ai` (bawaan domain 20).
fn batas_harian() -> u64 {
    laravel::config()
        .section::<Ai>()
        .free_daily_messages
        .unwrap_or(konsumsi_domain::BATAS_HARIAN_BAWAAN)
}

/// Batas pesan per sesi dari section config `Ai` (bawaan domain 400).
fn maks_pesan_sesi() -> u64 {
    laravel::config()
        .section::<Ai>()
        .max_messages_per_session
        .unwrap_or(sesi_domain::MAKS_PESAN_PER_SESI_BAWAAN)
}

// ---------------------------------------------------------------------------
// DTO sesi & pesan (padanan bentuk lama)
// ---------------------------------------------------------------------------

/// Satu lampiran pesan pada DTO.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LampiranDto {
    pub name: String,
    pub size: u64,
}

/// Satu pesan pada DTO sesi.
#[derive(Clone, Debug, Serialize)]
pub struct PesanDto {
    pub role: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<LampiranDto>>,
    #[serde(rename = "createdAt")]
    pub created_at: laravel::time::Timestamp,
}

/// DTO sesi lengkap beserta pesan (padanan `AiSessionDto` lama).
#[derive(Clone, Debug, Serialize)]
pub struct SesiDto {
    pub id: u64,
    pub tool: String,
    pub title: String,
    pub messages: Vec<PesanDto>,
    #[serde(rename = "createdAt")]
    pub created_at: laravel::time::Timestamp,
    #[serde(rename = "updatedAt")]
    pub updated_at: laravel::time::Timestamp,
}

/// Ringkasan sesi untuk daftar (padanan `AiSessionSummary` lama).
#[derive(Clone, Debug, Serialize)]
pub struct RingkasanSesiDto {
    pub id: u64,
    pub tool: String,
    pub title: String,
    #[serde(rename = "messagesCount")]
    pub messages_count: u64,
    #[serde(rename = "createdAt")]
    pub created_at: laravel::time::Timestamp,
    #[serde(rename = "updatedAt")]
    pub updated_at: laravel::time::Timestamp,
}

/// Hasil daftar sesi: `{items,total}` lama.
#[derive(Clone, Debug, Serialize)]
pub struct DaftarSesiDto {
    pub items: Vec<RingkasanSesiDto>,
    pub total: u64,
}

fn pesan_dto(pesan: &AiMessage) -> PesanDto {
    PesanDto {
        role: pesan.role.sebagai_str().to_owned(),
        text: pesan.text.clone(),
        attachments: pesan.attachments.as_ref().map(|json| {
            json.0
                .iter()
                .map(|l| LampiranDto {
                    name: l.name.clone(),
                    size: l.size,
                })
                .collect()
        }),
        created_at: pesan.created_at,
    }
}

async fn pesan_sesi(session_id: u64) -> Result<Vec<AiMessage>, Galat> {
    AiMessage::query()
        .filter(AiMessage::session_id.eq(session_id))
        .order_by(AiMessage::created_at.asc())
        .order_by(AiMessage::id.asc())
        .get()
        .await
        .map_err(sistem)
}

fn sesi_dto(sesi: &AiSession, pesan: &[AiMessage]) -> SesiDto {
    SesiDto {
        id: sesi.id,
        tool: sesi.tool.sebagai_str().to_owned(),
        title: sesi.title.clone(),
        messages: pesan.iter().map(pesan_dto).collect(),
        created_at: sesi.created_at,
        updated_at: sesi.updated_at,
    }
}

async fn sesi_milik(user_id: u64, id: u64) -> Result<AiSession, Galat> {
    match AiSession::first_where(AiSession::id.eq(id) & AiSession::user_id.eq(user_id)).await {
        Ok(Some(sesi)) => Ok(sesi),
        Ok(None) => Err(Galat::baru(JenisGalat::TidakAda, "Sesi tidak ditemukan")),
        Err(e) => Err(sistem(e)),
    }
}

/// Daftar sesi milik pengguna (maks 200, terbaru diperbarui di depan).
pub async fn daftar_sesi(user_id: u64) -> HasilProses<DaftarSesiDto> {
    let sesi_list = match AiSession::query()
        .filter(AiSession::user_id.eq(user_id))
        .order_by(AiSession::updated_at.desc())
        .order_by(AiSession::id.desc())
        .limit(200)
        .get()
        .await
    {
        Ok(list) => list,
        Err(e) => return gagal(sistem(e)),
    };
    // Hitung pesan per sesi dalam SATU query tergrup (tanpa N+1).
    let ids: Vec<u64> = sesi_list.iter().map(|s| s.id).collect();
    let mut jumlah: std::collections::HashMap<u64, u64> = std::collections::HashMap::new();
    if !ids.is_empty() {
        #[derive(laravel::db::FromRow)]
        struct HitungBaris {
            session_id: u64,
            jumlah: u64,
        }
        let baris: Vec<HitungBaris> = match laravel::db::table("ai_messages")
            .filter(col("session_id").is_in(&ids))
            .select((col("session_id").alias("session_id"), col("*").count().alias("jumlah")))
            .group_by([col("session_id")])
            .get()
            .await
        {
            Ok(baris) => baris,
            Err(e) => return gagal(sistem(e)),
        };
        for b in baris {
            jumlah.insert(b.session_id, b.jumlah);
        }
    }
    let items = sesi_list
        .iter()
        .map(|s| RingkasanSesiDto {
            id: s.id,
            tool: s.tool.sebagai_str().to_owned(),
            title: s.title.clone(),
            messages_count: jumlah.get(&s.id).copied().unwrap_or(0),
            created_at: s.created_at,
            updated_at: s.updated_at,
        })
        .collect::<Vec<_>>();
    let total = items.len() as u64;
    HasilProses::Sukses(DaftarSesiDto { items, total })
}

/// Masukan buat sesi (sudah diterjemahkan handler dari HTTP).
pub struct BuatSesiMasuk {
    pub tool: String,
    pub title: Option<String>,
}

/// Buat sesi baru milik pengguna dengan judul bawaan bila kosong.
pub async fn buat_sesi(user_id: u64, masuk: BuatSesiMasuk) -> HasilProses<SesiDto> {
    let Some(tool) = ToolAi::dari_str(&masuk.tool) else {
        return gagal(Galat::baru(
            JenisGalat::TidakValid,
            format!("Tool AI {} tidak dikenal", masuk.tool),
        ));
    };
    let title = masuk
        .title
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| sesi_domain::JUDUL_BAWAAN.to_owned());
    match create!(AiSession { user_id, tool, title }).await {
        Ok(sesi) => HasilProses::Sukses(sesi_dto(&sesi, &[])),
        Err(e) => gagal(sistem(e)),
    }
}

/// Ambil satu sesi milik pengguna beserta pesannya.
pub async fn ambil_sesi(user_id: u64, id: u64) -> HasilProses<SesiDto> {
    let sesi = match sesi_milik(user_id, id).await {
        Ok(sesi) => sesi,
        Err(g) => return gagal(g),
    };
    match pesan_sesi(sesi.id).await {
        Ok(pesan) => HasilProses::Sukses(sesi_dto(&sesi, &pesan)),
        Err(g) => gagal(g),
    }
}

/// Ganti judul satu sesi milik pengguna.
pub async fn ganti_judul(user_id: u64, id: u64, title: &str) -> HasilProses<SesiDto> {
    let mut sesi = match sesi_milik(user_id, id).await {
        Ok(sesi) => sesi,
        Err(g) => return gagal(g),
    };
    if let Err(e) = update!(sesi {
        title: title.to_owned()
    })
    .await
    {
        return gagal(sistem(e));
    }
    match pesan_sesi(sesi.id).await {
        Ok(pesan) => HasilProses::Sukses(sesi_dto(&sesi, &pesan)),
        Err(g) => gagal(g),
    }
}

/// Hapus satu sesi milik pengguna (pesan ikut terhapus via FK cascade).
pub async fn hapus_sesi(user_id: u64, id: u64) -> HasilProses<serde_json::Value> {
    let sesi = match sesi_milik(user_id, id).await {
        Ok(sesi) => sesi,
        Err(g) => return gagal(g),
    };
    match sesi.delete().await {
        Ok(_) => HasilProses::Sukses(serde_json::json!({ "success": true })),
        Err(e) => gagal(sistem(e)),
    }
}

/// Hapus semua sesi milik pengguna (`{success,deleted}` lama).
pub async fn hapus_semua_sesi(user_id: u64) -> HasilProses<serde_json::Value> {
    match AiSession::query().filter(AiSession::user_id.eq(user_id)).delete().await {
        Ok(deleted) => HasilProses::Sukses(serde_json::json!({
            "success": true,
            "deleted": deleted,
        })),
        Err(e) => gagal(sistem(e)),
    }
}

// ---------------------------------------------------------------------------
// Pengaturan harga (singleton) + produk
// ---------------------------------------------------------------------------

/// Isi pengaturan harga ter muat: baris settings + produk dari tabelnya.
struct Pengaturan {
    baris: AiPricingSettings,
    topup: Vec<harga_domain::ProdukTopup>,
    langganan: Vec<harga_domain::ProdukLangganan>,
}

fn topup_domain(baris: &AiTopupProduct) -> harga_domain::ProdukTopup {
    harga_domain::ProdukTopup {
        id: baris.product_id.clone(),
        label: baris.label.clone(),
        amount: baris.amount as i64,
        price: baris.price as i64,
    }
}

fn langganan_domain(baris: &AiSubscriptionPlan) -> harga_domain::ProdukLangganan {
    harga_domain::ProdukLangganan {
        id: baris.plan_id.clone(),
        label: baris.label.clone(),
        duration_days: baris.duration_days,
        price: baris.price as i64,
        original_price: baris.original_price.map(|o| o as i64),
        discount_label: baris.discount_label.clone(),
    }
}

/// Muat pengaturan singleton; buat baris bawaan + 3 paket topup lama bila
/// belum ada (port `getPricingSettings` lama).
async fn muat_pengaturan() -> Result<Pengaturan, Galat> {
    let baris = match AiPricingSettings::first_where(AiPricingSettings::key.eq("default")).await {
        Ok(Some(baris)) => baris,
        Ok(None) => {
            let baru = create!(AiPricingSettings {
                key: "default".to_owned(),
                currency: "IDR".to_owned(),
                input_per_1m: 150_000,
                output_per_1m: 75_000,
                cache_per_1m: 30_000,
                min_topup_amount: 10_000,
                tax_percent: 0.0,
            })
            .await
            .map_err(sistem)?;
            for (i, p) in harga_domain::bawaan_topup().iter().enumerate() {
                let _ = create!(AiTopupProduct {
                    settings_id: baru.id,
                    product_id: p.id.clone(),
                    label: p.label.clone(),
                    amount: p.amount.max(0) as u64,
                    price: p.price.max(0) as u64,
                    urutan: i as i64,
                })
                .await
                .map_err(sistem)?;
            }
            baru
        }
        Err(e) => return Err(sistem(e)),
    };
    let topup_baris = AiTopupProduct::query()
        .filter(AiTopupProduct::settings_id.eq(baris.id))
        .order_by(AiTopupProduct::urutan.asc())
        .order_by(AiTopupProduct::id.asc())
        .get()
        .await
        .map_err(sistem)?;
    let langganan_baris = AiSubscriptionPlan::query()
        .filter(AiSubscriptionPlan::settings_id.eq(baris.id))
        .order_by(AiSubscriptionPlan::urutan.asc())
        .order_by(AiSubscriptionPlan::id.asc())
        .get()
        .await
        .map_err(sistem)?;
    Ok(Pengaturan {
        baris,
        topup: topup_baris.iter().map(topup_domain).collect(),
        langganan: langganan_baris.iter().map(langganan_domain).collect(),
    })
}

fn tarif_dari(pengaturan: &Pengaturan) -> TarifToken {
    TarifToken {
        input_per_1m: pengaturan.baris.input_per_1m as i64,
        output_per_1m: pengaturan.baris.output_per_1m as i64,
        cache_per_1m: pengaturan.baris.cache_per_1m as i64,
    }
}

/// DTO pengaturan harga (padanan `AiPricingDto` lama).
#[derive(Clone, Debug, Serialize)]
pub struct HargaDto {
    pub currency: String,
    #[serde(rename = "inputPer1M")]
    pub input_per_1m: u64,
    #[serde(rename = "outputPer1M")]
    pub output_per_1m: u64,
    #[serde(rename = "cachePer1M")]
    pub cache_per_1m: u64,
    #[serde(rename = "topupProducts")]
    pub topup_products: Vec<TopupDto>,
    #[serde(rename = "minTopupAmount")]
    pub min_topup_amount: u64,
    #[serde(rename = "subscriptionPlans")]
    pub subscription_plans: Vec<PlanDto>,
    #[serde(rename = "taxPercent")]
    pub tax_percent: f64,
}

/// DTO satu paket top-up pada pengaturan harga.
#[derive(Clone, Debug, Serialize)]
pub struct TopupDto {
    pub id: String,
    pub label: String,
    pub amount: i64,
    pub price: i64,
}

/// DTO satu paket langganan pada pengaturan harga.
#[derive(Clone, Debug, Serialize)]
pub struct PlanDto {
    pub id: String,
    pub label: String,
    #[serde(rename = "durationDays")]
    pub duration_days: i64,
    pub price: i64,
    #[serde(rename = "originalPrice", skip_serializing_if = "Option::is_none")]
    pub original_price: Option<i64>,
    #[serde(rename = "discountLabel", skip_serializing_if = "Option::is_none")]
    pub discount_label: Option<String>,
}

fn harga_dto(pengaturan: &Pengaturan) -> HargaDto {
    HargaDto {
        currency: pengaturan.baris.currency.clone(),
        input_per_1m: pengaturan.baris.input_per_1m,
        output_per_1m: pengaturan.baris.output_per_1m,
        cache_per_1m: pengaturan.baris.cache_per_1m,
        topup_products: harga_domain::sanitasi_topup(pengaturan.topup.clone())
            .iter()
            .map(|p| TopupDto {
                id: p.id.clone(),
                label: p.label.clone(),
                amount: p.amount,
                price: p.price,
            })
            .collect(),
        min_topup_amount: pengaturan.baris.min_topup_amount,
        subscription_plans: harga_domain::sanitasi_langganan(pengaturan.langganan.clone())
            .iter()
            .map(|p| PlanDto {
                id: p.id.clone(),
                label: p.label.clone(),
                duration_days: p.duration_days,
                price: p.price,
                original_price: p.original_price,
                discount_label: p.discount_label.clone(),
            })
            .collect(),
        tax_percent: pengaturan.baris.tax_percent.clamp(0.0, 100.0),
    }
}

/// Ambil pengaturan harga (admin ditegakkan handler/actions — lihat
/// `ubah_harga`; baca juga admin per paritas lama).
pub async fn ambil_harga(peran: &str) -> HasilProses<HargaDto> {
    if peran != PERAN_ADMIN {
        return gagal(Galat::baru(
            JenisGalat::TidakBerizin,
            "Hanya admin yang boleh melihat pengaturan harga AI",
        ));
    }
    match muat_pengaturan().await {
        Ok(p) => HasilProses::Sukses(harga_dto(&p)),
        Err(g) => gagal(g),
    }
}

/// Masukan ubah harga (field hadir = diubah, port `$set` lama).
#[derive(Default)]
pub struct UbahHargaMasuk {
    pub currency: Option<String>,
    pub input_per_1m: Option<u64>,
    pub output_per_1m: Option<u64>,
    pub cache_per_1m: Option<u64>,
    pub topup_products: Option<Vec<harga_domain::ProdukTopup>>,
    pub min_topup_amount: Option<u64>,
    pub subscription_plans: Option<Vec<harga_domain::ProdukLangganan>>,
    pub tax_percent: Option<f64>,
}

/// Ubah pengaturan harga (admin). Daftar produk yang diberikan menggantikan
/// seluruh isi tabel produknya (setelah sanitasi domain lama).
pub async fn ubah_harga(peran: &str, masuk: UbahHargaMasuk) -> HasilProses<HargaDto> {
    if peran != PERAN_ADMIN {
        return gagal(Galat::baru(
            JenisGalat::TidakBerizin,
            "Hanya admin yang boleh mengubah pengaturan harga AI",
        ));
    }
    let mut pengaturan = match muat_pengaturan().await {
        Ok(p) => p,
        Err(g) => return gagal(g),
    };
    let mut baris = pengaturan.baris;
    let baru_currency = masuk
        .currency
        .map(|c| {
            let c = c.trim().to_owned();
            if c.is_empty() { "IDR".to_owned() } else { c }
        })
        .unwrap_or_else(|| baris.currency.clone());
    let baru_input = masuk.input_per_1m.unwrap_or(baris.input_per_1m);
    let baru_output = masuk.output_per_1m.unwrap_or(baris.output_per_1m);
    let baru_cache = masuk.cache_per_1m.unwrap_or(baris.cache_per_1m);
    let baru_min = masuk.min_topup_amount.unwrap_or(baris.min_topup_amount);
    let baru_pajak = masuk
        .tax_percent
        .map(|t| t.clamp(0.0, 100.0))
        .unwrap_or(baris.tax_percent);
    if let Err(e) = update!(baris {
        currency: baru_currency,
        input_per_1m: baru_input,
        output_per_1m: baru_output,
        cache_per_1m: baru_cache,
        min_topup_amount: baru_min,
        tax_percent: baru_pajak,
    })
    .await
    {
        return gagal(sistem(e));
    }
    if let Some(daftar) = masuk.topup_products {
        let bersih = harga_domain::sanitasi_topup(daftar);
        if let Err(e) = AiTopupProduct::query()
            .filter(AiTopupProduct::settings_id.eq(baris.id))
            .delete()
            .await
        {
            return gagal(sistem(e));
        }
        for (i, p) in bersih.iter().enumerate() {
            if let Err(e) = create!(AiTopupProduct {
                settings_id: baris.id,
                product_id: p.id.clone(),
                label: p.label.clone(),
                amount: p.amount.max(0) as u64,
                price: p.price.max(0) as u64,
                urutan: i as i64,
            })
            .await
            {
                return gagal(sistem(e));
            }
        }
        pengaturan.topup = bersih;
    }
    if let Some(daftar) = masuk.subscription_plans {
        let bersih = harga_domain::sanitasi_langganan(daftar);
        if let Err(e) = AiSubscriptionPlan::query()
            .filter(AiSubscriptionPlan::settings_id.eq(baris.id))
            .delete()
            .await
        {
            return gagal(sistem(e));
        }
        for (i, p) in bersih.iter().enumerate() {
            if let Err(e) = create!(AiSubscriptionPlan {
                settings_id: baris.id,
                plan_id: p.id.clone(),
                label: p.label.clone(),
                duration_days: p.duration_days,
                price: p.price.max(0) as u64,
                original_price: p.original_price.map(|o| o.max(0) as u64),
                discount_label: p.discount_label.clone(),
                urutan: i as i64,
            })
            .await
            {
                return gagal(sistem(e));
            }
        }
        pengaturan.langganan = bersih;
    }
    pengaturan.baris = baris;
    HasilProses::Sukses(harga_dto(&pengaturan))
}

// ---------------------------------------------------------------------------
// Produk yang bisa dibeli (checkout)
// ---------------------------------------------------------------------------

/// DTO satu produk yang bisa dibeli (padanan `AiProduct` lama).
#[derive(Clone, Debug, Serialize)]
pub struct ProdukDto {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub price: i64,
    pub amount: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtotal: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tax: Option<i64>,
    #[serde(rename = "taxPercent", skip_serializing_if = "Option::is_none")]
    pub tax_percent: Option<f64>,
    #[serde(rename = "originalPrice", skip_serializing_if = "Option::is_none")]
    pub original_price: Option<i64>,
    #[serde(rename = "discountLabel", skip_serializing_if = "Option::is_none")]
    pub discount_label: Option<String>,
    #[serde(rename = "durationDays", skip_serializing_if = "Option::is_none")]
    pub duration_days: Option<i64>,
}

/// Daftar produk dari pengaturan DB saja (langganan dengan pajak + topup).
/// Fallback env produk lama dibuang per keputusan migrasi.
fn produk_dari(pengaturan: &Pengaturan) -> Vec<ProdukDto> {
    let dto_harga = harga_dto(pengaturan);
    let mut produk: Vec<ProdukDto> = dto_harga
        .subscription_plans
        .iter()
        .map(|p| {
            let (subtotal, pajak, total) = harga_domain::hitung_pajak(p.price, dto_harga.tax_percent);
            ProdukDto {
                id: p.id.clone(),
                kind: "subscription".to_owned(),
                label: p.label.clone(),
                price: total,
                amount: p.duration_days,
                balance: None,
                subtotal: Some(subtotal),
                tax: Some(pajak),
                tax_percent: Some(dto_harga.tax_percent),
                original_price: p.original_price.filter(|o| *o > subtotal),
                discount_label: p.discount_label.clone(),
                duration_days: Some(p.duration_days),
            }
        })
        .collect();
    produk.extend(dto_harga.topup_products.iter().map(|p| ProdukDto {
        id: p.id.clone(),
        kind: "topup".to_owned(),
        label: p.label.clone(),
        price: p.price,
        amount: p.amount,
        balance: Some(p.amount),
        subtotal: None,
        tax: None,
        tax_percent: None,
        original_price: None,
        discount_label: None,
        duration_days: None,
    }));
    produk
}

/// Daftar produk yang bisa dibeli (`GET ai/billing/products` lama).
pub async fn daftar_produk() -> HasilProses<Vec<ProdukDto>> {
    match muat_pengaturan().await {
        Ok(p) => HasilProses::Sukses(produk_dari(&p)),
        Err(g) => gagal(g),
    }
}

// ---------------------------------------------------------------------------
// Usage & konsumsi (billing per pesan)
// ---------------------------------------------------------------------------

/// Saldo saat ini dalam mikro-IDR (Σ delta ledger; 0 bila belum ada entri).
async fn saldo_mikro(user_id: u64) -> Result<i64, Galat> {
    AiCreditLedger::query()
        .filter(AiCreditLedger::user_id.eq(user_id))
        .sum(AiCreditLedger::delta_micro)
        .await
        .map(|o| o.unwrap_or(0))
        .map_err(sistem)
}

async fn langganan_pengguna(user_id: u64) -> Result<Option<AiSubscription>, Galat> {
    AiSubscription::first_where(AiSubscription::user_id.eq(user_id))
        .await
        .map_err(sistem)
}

async fn baris_harian(user_id: u64, tanggal: jiff::civil::Date) -> Result<Option<AiUsageDaily>, Galat> {
    AiUsageDaily::first_where(AiUsageDaily::user_id.eq(user_id) & AiUsageDaily::date.eq(tanggal))
        .await
        .map_err(sistem)
}

/// Pastikan baris pemakaian hari ini ada (kunci klaim atomik); bentrok unik
/// berarti baris sudah dibuat proses lain — aman diabaikan.
async fn pastikan_baris_harian(user_id: u64, tanggal: jiff::civil::Date) -> Result<(), Galat> {
    if baris_harian(user_id, tanggal).await?.is_some() {
        return Ok(());
    }
    match create!(AiUsageDaily { user_id, date: tanggal }).await {
        Ok(_) => Ok(()),
        Err(_) => Ok(()),
    }
}

/// Satu UPDATE atomik menaikkan kolom pemakaian; bila `batas` terisi hanya
/// baris dengan `user_messages < batas` yang tercocokkan (klaim kuota anti
/// race port lama). Mengembalikan jumlah baris terpengaruh (0/1).
async fn tambah_pemakaian(
    user_id: u64,
    tanggal: jiff::civil::Date,
    rincian: &RincianToken,
    biaya_mikro: i64,
    hitung_pesan: bool,
    batas: Option<u64>,
) -> Result<u64, Galat> {
    let mut query = laravel::db::table("ai_usage_daily")
        .filter(col("user_id").eq(user_id))
        .filter(col("date").eq(tanggal));
    if let Some(batas) = batas {
        query = query.filter(col("user_messages").lt(batas));
    }
    let tokens = rincian.total();
    let input = rincian.input;
    let output = rincian.output;
    let cache = rincian.cache;
    let terpengaruh = if hitung_pesan {
        query
            .update(values! {
                tokens_used: col("tokens_used") + tokens,
                input_tokens: col("input_tokens") + input,
                output_tokens: col("output_tokens") + output,
                cache_tokens: col("cache_tokens") + cache,
                cost_used_micro: col("cost_used_micro") + biaya_mikro,
                user_messages: col("user_messages") + 1_u64,
            })
            .await
    } else {
        query
            .update(values! {
                tokens_used: col("tokens_used") + tokens,
                input_tokens: col("input_tokens") + input,
                output_tokens: col("output_tokens") + output,
                cache_tokens: col("cache_tokens") + cache,
                cost_used_micro: col("cost_used_micro") + biaya_mikro,
            })
            .await
    };
    terpengaruh.map_err(sistem)
}

/// DTO status langganan Pro pada usage.
#[derive(Clone, Debug, Serialize)]
pub struct ProDto {
    pub active: bool,
    #[serde(rename = "expiresAt")]
    pub expires_at: Option<laravel::time::Timestamp>,
}

/// DTO kuota gratis pada usage.
#[derive(Clone, Debug, Serialize)]
pub struct KuotaDto {
    #[serde(rename = "usedToday")]
    pub used_today: u64,
    pub limit: u64,
    pub remaining: u64,
}

/// DTO rincian token hari ini pada usage.
#[derive(Clone, Debug, Serialize)]
pub struct RincianDto {
    #[serde(rename = "inputTokens")]
    pub input_tokens: u64,
    #[serde(rename = "outputTokens")]
    pub output_tokens: u64,
    #[serde(rename = "cacheTokens")]
    pub cache_tokens: u64,
    #[serde(rename = "totalTokens")]
    pub total_tokens: u64,
}

/// DTO usage lengkap (padanan `AiUsageDto` lama).
#[derive(Clone, Debug, Serialize)]
pub struct UsageDto {
    pub plan: String,
    pub pro: ProDto,
    pub balance: f64,
    pub credits: f64,
    pub free: KuotaDto,
    #[serde(rename = "tokensUsedToday")]
    pub tokens_used_today: u64,
    #[serde(rename = "tokenBreakdownToday")]
    pub token_breakdown_today: RincianDto,
    #[serde(rename = "costUsedToday")]
    pub cost_used_today: f64,
    pub pricing: HargaDto,
    #[serde(rename = "canUse")]
    pub can_use: bool,
    #[serde(rename = "blockReason")]
    pub block_reason: Option<String>,
}

/// Keadaan konsumsi ter muat dari DB (langganan + pemakaian hari ini + saldo).
struct KeadaanTermuat {
    keadaan: konsumsi_domain::KeadaanKonsumsi,
    langganan: Option<AiSubscription>,
    harian: Option<AiUsageDaily>,
    pengaturan: Pengaturan,
}

async fn muat_keadaan(user_id: u64) -> Result<KeadaanTermuat, Galat> {
    let sekarang = crate::adaptor::waktu::sekarang();
    let tanggal = langganan_domain::tanggal_hari_ini(sekarang);
    let langganan = langganan_pengguna(user_id).await?;
    let harian = baris_harian(user_id, tanggal).await?;
    let saldo = saldo_mikro(user_id).await?;
    let pro_aktif = langganan
        .as_ref()
        .is_some_and(|s| langganan_domain::pro_aktif(s.status.sebagai_str(), s.expires_at, sekarang));
    Ok(KeadaanTermuat {
        keadaan: konsumsi_domain::KeadaanKonsumsi {
            pro_aktif,
            terpakai_hari_ini: harian.as_ref().map(|h| h.user_messages).unwrap_or(0),
            batas_harian: batas_harian(),
            saldo_mikro: saldo,
        },
        langganan,
        harian,
        pengaturan: muat_pengaturan().await?,
    })
}

fn usage_dari(term: &KeadaanTermuat) -> UsageDto {
    let k = &term.keadaan;
    let harian = term.harian.as_ref();
    let saldo_rupiah = mikro_ke_rupiah(k.saldo_mikro);
    UsageDto {
        plan: if k.pro_aktif { "pro" } else { "free" }.to_owned(),
        pro: ProDto {
            active: k.pro_aktif,
            expires_at: if k.pro_aktif {
                term.langganan.as_ref().map(|s| s.expires_at)
            } else {
                None
            },
        },
        balance: saldo_rupiah,
        credits: saldo_rupiah,
        free: KuotaDto {
            used_today: k.terpakai_hari_ini,
            limit: k.batas_harian,
            remaining: k.batas_harian.saturating_sub(k.terpakai_hari_ini),
        },
        tokens_used_today: harian.map(|h| h.tokens_used).unwrap_or(0),
        token_breakdown_today: RincianDto {
            input_tokens: harian.map(|h| h.input_tokens).unwrap_or(0),
            output_tokens: harian.map(|h| h.output_tokens).unwrap_or(0),
            cache_tokens: harian.map(|h| h.cache_tokens).unwrap_or(0),
            total_tokens: harian.map(|h| h.tokens_used).unwrap_or(0),
        },
        cost_used_today: mikro_ke_rupiah(harian.map(|h| h.cost_used_micro).unwrap_or(0)),
        pricing: harga_dto(&term.pengaturan),
        can_use: konsumsi_domain::bisa_pakai(k),
        block_reason: konsumsi_domain::alasan_blokir(k).map(str::to_owned),
    }
}

/// DTO langganan ringkas untuk shared props web.
#[derive(Clone, Debug, Serialize)]
pub struct LanggananSingkatDto {
    pub status: String,
    #[serde(rename = "expiresAt")]
    pub expires_at: Option<laravel::time::Timestamp>,
}

/// DTO status ringkas platform untuk shared props Inertia: saldo mikro +
/// langganan tanpa memuat pengaturan harga (ringan, jalan tiap halaman web).
#[derive(Clone, Debug, Serialize)]
pub struct StatusSingkatDto {
    #[serde(rename = "saldoMicro")]
    pub saldo_micro: i64,
    pub langganan: Option<LanggananSingkatDto>,
}

/// Status ringkas pengguna untuk shared props web (saldo + langganan).
pub async fn status_platform(user_id: u64) -> HasilProses<StatusSingkatDto> {
    let saldo = match saldo_mikro(user_id).await {
        Ok(saldo) => saldo,
        Err(g) => return gagal(g),
    };
    let langganan = match langganan_pengguna(user_id).await {
        Ok(langganan) => langganan,
        Err(g) => return gagal(g),
    };
    HasilProses::Sukses(StatusSingkatDto {
        saldo_micro: saldo,
        langganan: langganan.map(|baris| LanggananSingkatDto {
            status: baris.status.sebagai_str().to_owned(),
            expires_at: Some(baris.expires_at),
        }),
    })
}

/// Usage pengguna saat ini (`GET ai/billing/usage` lama).
pub async fn usage_pengguna(user_id: u64) -> HasilProses<UsageDto> {
    match muat_keadaan(user_id).await {
        Ok(term) => HasilProses::Sukses(usage_dari(&term)),
        Err(g) => gagal(g),
    }
}

/// Hasil konsumsi satu pesan (padanan `AiConsumeResult` lama; uang mikro).
pub struct HasilKonsumsi {
    pub usage: UsageDto,
    pub plan: String,
    pub rincian: RincianToken,
    pub biaya_mikro: i64,
    pub dari_saldo: bool,
}

/// Konsumsi satu pesan setelah jawaban relay sukses (port
/// `consumeForMessage` lama): keputusan domain → klaim kuota atomik /
/// debit ledger + kompensasi race / penolakan 402. `rincian_layanan`
/// dipakai bila layanan eksternal melaporkan usage nyata; selain itu
/// estimasi lama dari teks.
pub async fn consume_for_message(
    user_id: u64,
    teks: &str,
    jumlah_lampiran: u64,
    balasan: Option<&str>,
    rincian_layanan: Option<RincianToken>,
) -> HasilProses<HasilKonsumsi> {
    let term = match muat_keadaan(user_id).await {
        Ok(term) => term,
        Err(g) => return gagal(g),
    };
    let rincian = rincian_layanan.unwrap_or_else(|| estimasi_token(teks, jumlah_lampiran, balasan));
    let biaya = biaya_mikro(&rincian, &tarif_dari(&term.pengaturan));
    let tanggal = langganan_domain::tanggal_hari_ini(sekarang());
    match konsumsi_domain::putuskan(&term.keadaan, biaya) {
        konsumsi_domain::KeputusanKonsumsi::Pro => {
            if let Err(g) = catat_pemakaian(user_id, tanggal, &rincian, biaya, false, None).await {
                return gagal(g);
            }
            segar(user_id, "pro", rincian, biaya, false).await
        }
        konsumsi_domain::KeputusanKonsumsi::KuotaGratis => {
            // Klaim ATOMIK: satu UPDATE bersyarat user_messages < batas.
            if let Err(g) = pastikan_baris_harian(user_id, tanggal).await {
                return gagal(g);
            }
            match tambah_pemakaian(user_id, tanggal, &rincian, biaya, true, Some(term.keadaan.batas_harian)).await {
                Ok(1) => segar(user_id, "free", rincian, biaya, false).await,
                Ok(_) => {
                    // Race di batas: kuota baru saja habis oleh proses lain —
                    // nilai ulang keputusan dengan keadaan segar sekali jalan.
                    konsumsi_ulang(user_id, teks, jumlah_lampiran, balasan, rincian_layanan).await
                }
                Err(g) => gagal(g),
            }
        }
        konsumsi_domain::KeputusanKonsumsi::DebitSaldo => {
            let catatan = format!("AI in:{} out:{} cache:{}", rincian.input, rincian.output, rincian.cache);
            if let Err(e) = create!(AiCreditLedger {
                user_id,
                delta_micro: -biaya,
                reason: AlasanLedger::Consume,
                order_id: String::new(),
                note: catatan,
            })
            .await
            {
                return gagal(sistem(e));
            }
            // Invariant saldo non-negatif: debit paralel yang membuat saldo
            // minus dikembalikan penuh (refund-race) dan pesan ditolak.
            match saldo_mikro(user_id).await {
                Ok(saldo) if konsumsi_domain::perlu_kompensasi(saldo) => {
                    let _ = create!(AiCreditLedger {
                        user_id,
                        delta_micro: biaya,
                        reason: AlasanLedger::RefundRace,
                        order_id: String::new(),
                        note: "Kompensasi debit paralel (saldo tidak cukup)".to_owned(),
                    })
                    .await;
                    gagal(Galat::baru(
                        JenisGalat::AturanBisnis,
                        konsumsi_domain::PESAN_SALDO_KURANG,
                    ))
                }
                Ok(_) => match catat_pemakaian(user_id, tanggal, &rincian, biaya, false, None).await {
                    Ok(()) => segar(user_id, "free", rincian, biaya, true).await,
                    Err(g) => gagal(g),
                },
                Err(g) => gagal(g),
            }
        }
        konsumsi_domain::KeputusanKonsumsi::SaldoKurang => gagal(Galat::baru(
            JenisGalat::AturanBisnis,
            konsumsi_domain::PESAN_SALDO_KURANG,
        )),
        konsumsi_domain::KeputusanKonsumsi::KuotaHabis => gagal(Galat::baru(
            JenisGalat::AturanBisnis,
            konsumsi_domain::PESAN_KUOTA_HABIS,
        )),
    }
}

async fn konsumsi_ulang(
    user_id: u64,
    teks: &str,
    jumlah_lampiran: u64,
    balasan: Option<&str>,
    rincian_layanan: Option<RincianToken>,
) -> HasilProses<HasilKonsumsi> {
    // Jalan kedua hanya boleh mencapai DebitSaldo/Tolak (kuota sudah penuh
    // menurut baris atomik); keputusan domain yang sama dipakai apa adanya.
    Box::pin(consume_for_message(
        user_id,
        teks,
        jumlah_lampiran,
        balasan,
        rincian_layanan,
    ))
    .await
}

async fn catat_pemakaian(
    user_id: u64,
    tanggal: jiff::civil::Date,
    rincian: &RincianToken,
    biaya: i64,
    hitung_pesan: bool,
    batas: Option<u64>,
) -> Result<(), Galat> {
    pastikan_baris_harian(user_id, tanggal).await?;
    tambah_pemakaian(user_id, tanggal, rincian, biaya, hitung_pesan, batas).await?;
    Ok(())
}

async fn segar(
    user_id: u64,
    plan: &str,
    rincian: RincianToken,
    biaya: i64,
    dari_saldo: bool,
) -> HasilProses<HasilKonsumsi> {
    match usage_pengguna(user_id).await {
        HasilProses::Sukses(usage) => HasilProses::Sukses(HasilKonsumsi {
            usage,
            plan: plan.to_owned(),
            rincian,
            biaya_mikro: biaya,
            dari_saldo,
        }),
        HasilProses::DenganPeringatan { nilai, .. } => HasilProses::Sukses(HasilKonsumsi {
            usage: nilai,
            plan: plan.to_owned(),
            rincian,
            biaya_mikro: biaya,
            dari_saldo,
        }),
        HasilProses::Gagal(g) => gagal(g),
    }
}

// ---------------------------------------------------------------------------
// Relay ke layanan AI eksternal
// ---------------------------------------------------------------------------

/// Balasan layanan eksternal: teks jawaban + rincian usage bila dilaporkan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalasanLayanan {
    pub teks: String,
    pub rincian: Option<RincianToken>,
}

/// Uraikan respons layanan gaya OpenAI: `choices[0].message.content`.
/// `usage {prompt_tokens, completion_tokens, prompt_tokens_details.cached_tokens}`
/// dipakai bila hadir (cache dihitung terpisah agar tarif cache berlaku);
/// teks kosong/tak ada → `None` (pemanggil membalas 503 tanpa menagih).
pub fn parse_balasan_layanan(data: &Value) -> Option<BalasanLayanan> {
    let teks = data
        .get("choices")?
        .as_array()?
        .first()?
        .get("message")?
        .get("content")?
        .as_str()?
        .trim()
        .to_owned();
    if teks.is_empty() {
        return None;
    }
    let rincian = (|| {
        let usage = data.get("usage")?;
        let input = usage.get("prompt_tokens")?.as_u64()?;
        let output = usage.get("completion_tokens")?.as_u64()?;
        let cache = usage
            .get("prompt_tokens_details")
            .and_then(|d| d.get("cached_tokens"))
            .and_then(|c| c.as_u64())
            .or_else(|| usage.get("cache_tokens").and_then(|c| c.as_u64()))
            .unwrap_or(0);
        Some(RincianToken { input, output, cache })
    })();
    Some(BalasanLayanan { teks, rincian })
}

fn kredensial(tool: ToolAi) -> (String, String, u64) {
    let config = laravel::config();
    let ai: &Ai = config.section();
    let teks = |nilai: &Option<String>| nilai.as_deref().unwrap_or("").trim().to_owned();
    let (url, kunci) = match tool {
        ToolAi::Medical => (teks(&ai.medical_base_url), teks(&ai.medical_api_key)),
        ToolAi::Documents => (teks(&ai.documents_base_url), teks(&ai.documents_api_key)),
    };
    let timeout_ms = ai.service_timeout_ms.unwrap_or(120_000);
    (url, kunci, timeout_ms)
}

/// Relay satu pertanyaan ke layanan eksternal milik tool (URL endpoint
/// LENGKAP dari env). Belum dikonfigurasi / gagal / jawaban kosong →
/// `None`; pemanggil membalas 503 jujur dan tidak menagih apa pun.
async fn relay(tool: ToolAi, teks: &str) -> Option<BalasanLayanan> {
    let (url, kunci, timeout_ms) = kredensial(tool);
    if url.is_empty() || kunci.is_empty() {
        return None;
    }
    let url = url.trim_end_matches('/');
    let respons = client::post(url)
        .token(kunci.as_str())
        .timeout(Duration::from_millis(timeout_ms))
        .json(serde_json::json!({
            "messages": [{ "role": "user", "content": teks }],
        }))
        .await
        .ok()?;
    if !respons.successful() {
        return None;
    }
    let data: Value = respons.json().ok()?;
    parse_balasan_layanan(&data)
}

// ---------------------------------------------------------------------------
// Pesan sesi (relay + konsumsi) dan pesan tamu
// ---------------------------------------------------------------------------

/// Masukan tambah pesan (sudah diterjemahkan handler dari HTTP).
pub struct PesanMasuk {
    pub text: String,
    pub attachments: Vec<Lampiran>,
}

/// Hasil tambah pesan (padanan balik `appendMessage` lama).
pub struct HasilPesan {
    pub session: SesiDto,
    pub usage: UsageDto,
    pub assistant_text: String,
    /// Id pesan asisten tersimpan (dipakai alur stream SSE pada `done`).
    pub assistant_id: u64,
    pub rincian: RincianToken,
    /// Pemakaian yang dilaporkan layanan eksternal (`None` = estimasi).
    pub rincian_layanan: Option<RincianToken>,
    pub biaya_mikro: i64,
}

/// Tambah pesan pengguna + balasan layanan eksternal ke satu sesi.
/// Urutan lama dipertahankan: cek sesi & batas → relay (gagal = 503,
/// tanpa tagihan) → konsumsi billing → simpan kedua pesan + judul otomatis.
pub async fn tambah_pesan(user_id: u64, id: u64, masuk: PesanMasuk) -> HasilProses<HasilPesan> {
    let sesi = match sesi_milik(user_id, id).await {
        Ok(sesi) => sesi,
        Err(g) => return gagal(g),
    };
    let jumlah = match AiMessage::query()
        .filter(AiMessage::session_id.eq(sesi.id))
        .count()
        .await
    {
        Ok(jumlah) => jumlah,
        Err(e) => return gagal(sistem(e)),
    };
    if !sesi_domain::boleh_tambah_pesan(jumlah, maks_pesan_sesi()) {
        return gagal(Galat::baru(
            JenisGalat::TidakValid,
            "Sesi sudah mencapai batas pesan. Mulai percakapan baru.",
        ));
    }
    let nama_lampiran: Vec<String> = masuk.attachments.iter().map(|l| l.name.clone()).collect();
    let teks_relay = sesi_domain::teks_relay(&masuk.text, &nama_lampiran);
    let Some(balasan) = relay(sesi.tool, &teks_relay).await else {
        return gagal(Galat::baru(
            JenisGalat::Sistem,
            sesi_domain::PESAN_LAYANAN_TIDAK_TERSEDIA,
        ));
    };
    let konsumsi = match consume_for_message(
        user_id,
        &masuk.text,
        masuk.attachments.len() as u64,
        Some(&balasan.teks),
        balasan.rincian,
    )
    .await
    {
        HasilProses::Sukses(k) => k,
        HasilProses::DenganPeringatan { nilai, .. } => nilai,
        HasilProses::Gagal(g) => return gagal(g),
    };
    let lampiran_json = if masuk.attachments.is_empty() {
        None
    } else {
        Some(Json(masuk.attachments.clone()))
    };
    if let Err(e) = create!(AiMessage {
        session_id: sesi.id,
        role: PeranPesan::User,
        text: masuk.text.clone(),
        attachments: lampiran_json,
    })
    .await
    {
        return gagal(sistem(e));
    }
    let asisten = match create!(AiMessage {
        session_id: sesi.id,
        role: PeranPesan::Assistant,
        text: balasan.teks.clone(),
        attachments: None::<Json<Vec<Lampiran>>>,
    })
    .await
    {
        Ok(pesan) => pesan,
        Err(e) => return gagal(sistem(e)),
    };
    let mut sesi = sesi;
    let judul_baru = sesi_domain::judul_untuk(&masuk.text, &sesi.title);
    if judul_baru != sesi.title
        && let Err(e) = update!(sesi { title: judul_baru }).await
    {
        return gagal(sistem(e));
    }
    let pesan = match pesan_sesi(sesi.id).await {
        Ok(pesan) => pesan,
        Err(g) => return gagal(g),
    };
    HasilProses::Sukses(HasilPesan {
        session: sesi_dto(&sesi, &pesan),
        usage: konsumsi.usage,
        assistant_text: balasan.teks,
        assistant_id: asisten.id,
        rincian: konsumsi.rincian,
        rincian_layanan: balasan.rincian,
        biaya_mikro: konsumsi.biaya_mikro,
    })
}

// ---------------------------------------------------------------------------
// Stream pesan SSE (gaya console): perilaku PERSIS tambah_pesan, potongan
// jawaban dipecah lapisan handler.
// ---------------------------------------------------------------------------

/// Nilai `kind` peristiwa `error` SSE pada stream pesan (kontrak frontend).
pub const STREAM_LAYANAN: &str = "service_unavailable";
pub const STREAM_SALDO: &str = "insufficient_balance";
pub const STREAM_TERLARANG: &str = "forbidden";
/// Di luar tiga jenis kontrak: sesi mencapai batas pesan (dilaporkan jujur).
pub const STREAM_BATAS_SESI: &str = "message_limit";
/// Di luar tiga jenis kontrak: kegagalan lain (DB dkk.).
pub const STREAM_INTERNAL: &str = "internal";

/// Galat alur stream pesan: jenis `kind` peristiwa `error` + pesan klien.
pub struct GalatStream {
    pub kind: &'static str,
    pub pesan: String,
}

/// Hasil alur stream pesan: jawaban utuh + pemakaian yang dilaporkan
/// layanan (`None` = tidak dilaporkan) + id pesan asisten tersimpan.
pub struct HasilStream {
    pub balasan: String,
    pub rincian: Option<RincianToken>,
    pub message_id: u64,
}

/// Petakan galat `tambah_pesan` ke jenis peristiwa `error` kontrak:
/// layanan gagal → `service_unavailable`, tagihan ditolak (saldo kurang /
/// kuota habis) → `insufficient_balance`, sesi bukan milik → `forbidden`.
fn galat_stream(galat: Galat) -> GalatStream {
    let kind = if galat.pesan == sesi_domain::PESAN_LAYANAN_TIDAK_TERSEDIA {
        STREAM_LAYANAN
    } else if galat.pesan == konsumsi_domain::PESAN_SALDO_KURANG || galat.pesan == konsumsi_domain::PESAN_KUOTA_HABIS {
        STREAM_SALDO
    } else if galat.jenis == JenisGalat::TidakAda {
        STREAM_TERLARANG
    } else if galat.jenis == JenisGalat::TidakValid {
        STREAM_BATAS_SESI
    } else {
        STREAM_INTERNAL
    };
    GalatStream {
        kind,
        pesan: galat.pesan,
    }
}

/// Alur kirim pesan untuk stream SSE: perilaku PERSIS `tambah_pesan`
/// (relay sekali, konsumsi SETELAH jawaban sukses, tanpa lampiran; pesan
/// tamu tidak lewat sini). Handler memecah jawaban jadi peristiwa `delta`.
pub async fn kirim_pesan_stream(user_id: u64, id: u64, teks: &str) -> Result<HasilStream, GalatStream> {
    match tambah_pesan(
        user_id,
        id,
        PesanMasuk {
            text: teks.to_owned(),
            attachments: Vec::new(),
        },
    )
    .await
    {
        HasilProses::Sukses(hasil) | HasilProses::DenganPeringatan { nilai: hasil, .. } => Ok(HasilStream {
            balasan: hasil.assistant_text,
            rincian: hasil.rincian_layanan,
            message_id: hasil.assistant_id,
        }),
        HasilProses::Gagal(galat) => Err(galat_stream(galat)),
    }
}

/// DTO balasan tamu publik (padanan `{reply, guest:true}` lama).
#[derive(Clone, Debug, Serialize)]
pub struct TamuDto {
    pub reply: String,
    pub guest: bool,
}

/// Pesan tamu publik: hanya tool `documents`, kuota 5 pesan/IP/24 jam di
/// cache framework (store database; kunci per IP + tanggal). Pencacah
/// dinaikkan dulu seperti lama — relay gagal pun kuota terpakai.
pub async fn pesan_tamu(ip: &str, teks: &str) -> HasilProses<TamuDto> {
    let tanggal = langganan_domain::tanggal_hari_ini(sekarang());
    let kunci_cache = tamu_domain::kunci_tamu(ip, &tanggal.to_string());
    let jumlah = match laravel::cache::increment_or_add(
        &kunci_cache,
        1_i64,
        Duration::from_secs(tamu_domain::UMUR_KUNCI_TAMU_DTK),
    )
    .await
    {
        Ok(jumlah) => jumlah,
        Err(e) => return gagal(sistem(e)),
    };
    if !tamu_domain::boleh_tamu(jumlah.max(0) as u64) {
        let _ = laravel::cache::decrement(&kunci_cache, 1_i64).await;
        return gagal(Galat::baru(JenisGalat::TidakBerizin, tamu_domain::PESAN_KUOTA_TAMU));
    }
    match relay(ToolAi::Documents, teks).await {
        Some(balasan) => HasilProses::Sukses(TamuDto {
            reply: balasan.teks,
            guest: true,
        }),
        None => gagal(Galat::baru(
            JenisGalat::Sistem,
            sesi_domain::PESAN_LAYANAN_TIDAK_TERSEDIA,
        )),
    }
}

// ---------------------------------------------------------------------------
// Checkout & pemenuhan order (delegasi modul pembayaran)
// ---------------------------------------------------------------------------

/// Masukan checkout (sudah diterjemahkan handler dari HTTP).
pub struct CheckoutMasuk {
    pub product_id: String,
    pub amount: Option<i64>,
}

/// DTO checkout (padanan balik `checkout` lama).
#[derive(Clone, Debug, Serialize)]
pub struct CheckoutDto {
    #[serde(rename = "orderId")]
    pub order_id: String,
    pub token: Option<String>,
    #[serde(rename = "redirectUrl")]
    pub redirect_url: Option<String>,
    #[serde(rename = "grossAmount")]
    pub gross_amount: i64,
    pub product: ProdukDto,
    pub mock: bool,
}

/// Hasil mentah pembuatan transaksi dari modul pembayaran.
struct TransaksiDibuat {
    order_id: String,
    /// Token Snap; string kosong berarti mode mock (gateway belum diatur).
    snap_token: String,
    redirect_url: String,
    gross_amount: i64,
    #[allow(dead_code)]
    status: String,
}

/// Mulai checkout lewat bagian order & pembayaran di berkas ini
/// (`mulai_checkout_ai`). Baris order & transaksi Snap dibuat di sana;
/// sisi ai tidak mengerjakan pemenuhan apa pun di sini.
async fn panggil_mulai_checkout(user_id: u64, order_id: &str, produk: &ProdukDto) -> Result<TransaksiDibuat, Galat> {
    let hasil = mulai_checkout_ai(MulaiCheckoutAi {
        user_id,
        order_id: order_id.to_owned(),
        product_id: produk.id.clone(),
        product_label: produk.label.clone(),
        product_kind: produk.kind.clone(),
        product_amount: produk.amount,
        gross_amount: produk.price,
    })
    .await?;
    Ok(TransaksiDibuat {
        order_id: hasil.order_id,
        snap_token: hasil.snap_token,
        redirect_url: hasil.redirect_url,
        gross_amount: hasil.gross_amount,
        status: hasil.status,
    })
}

/// Selesaikan order AI manual untuk dev-settle lewat actions publik di
/// berkas ini (bagian order & pembayaran; mode mock/dev).
async fn panggil_selesaikan_manual(order_id: &str, user_id: u64) -> Result<(), Galat> {
    selesaikan_order_ai_manual(order_id, user_id).await
}

/// OrderId AI mengikuti format lama: `ai-<productId>-<6 digit akhir userId>-<millis>`.
fn order_id_baru(product_id: &str, user_id: u64) -> String {
    let id_user = user_id.to_string();
    let akhir = &id_user[id_user.len().saturating_sub(6)..];
    format!("ai-{product_id}-{akhir}-{}", sekarang().as_millisecond())
}

/// Checkout: selesaikan produk dari pengaturan DB (atau topup custom),
/// lalu minta transaksi ke modul pembayaran. TANPA pemenuhan di sisi ai.
pub async fn checkout(user_id: u64, masuk: CheckoutMasuk) -> HasilProses<CheckoutDto> {
    let pengaturan = match muat_pengaturan().await {
        Ok(p) => p,
        Err(g) => return gagal(g),
    };
    let produk = if masuk.product_id == harga_domain::ID_TOPUP_CUSTOM {
        let Some(nominal) = masuk.amount.filter(|a| *a > 0) else {
            return gagal(Galat::baru(JenisGalat::TidakValid, "Nominal top-up tidak valid"));
        };
        if let Err(g) = harga_domain::validasi_topup_custom(
            nominal,
            pengaturan.baris.min_topup_amount as i64,
            &pengaturan.baris.currency,
        ) {
            return gagal(g);
        }
        ProdukDto {
            id: harga_domain::ID_TOPUP_CUSTOM.to_owned(),
            kind: "topup".to_owned(),
            label: harga_domain::label_topup_custom(nominal),
            price: nominal,
            amount: nominal,
            balance: Some(nominal),
            subtotal: None,
            tax: None,
            tax_percent: None,
            original_price: None,
            discount_label: None,
            duration_days: None,
        }
    } else {
        match produk_dari(&pengaturan).into_iter().find(|p| p.id == masuk.product_id) {
            Some(p) => p,
            None => {
                return gagal(Galat::baru(JenisGalat::TidakAda, "Produk tidak dikenal"));
            }
        }
    };
    let order_id = order_id_baru(&produk.id, user_id);
    match panggil_mulai_checkout(user_id, &order_id, &produk).await {
        Ok(transaksi) => HasilProses::Sukses(CheckoutDto {
            order_id: transaksi.order_id,
            token: if transaksi.snap_token.is_empty() {
                None
            } else {
                Some(transaksi.snap_token.clone())
            },
            redirect_url: if transaksi.redirect_url.is_empty() {
                None
            } else {
                Some(transaksi.redirect_url)
            },
            gross_amount: transaksi.gross_amount,
            product: produk,
            mock: transaksi.snap_token.is_empty(),
        }),
        Err(g) => gagal(g),
    }
}

/// DTO hasil dev-settle (padanan balik lama: id order + status).
#[derive(Clone, Debug, Serialize)]
pub struct DevSettleDto {
    #[serde(rename = "orderId")]
    pub order_id: String,
    pub status: String,
}

/// Setel manual order AI milik pengguna (dev/mock) — delegasi tipis ke
/// actions publik pembayaran; pemenuhan terjadi di pembayaran lewat
/// kontrak `PemenuhOrderAi`.
pub async fn dev_settle(user_id: u64, order_id: &str) -> HasilProses<DevSettleDto> {
    match panggil_selesaikan_manual(order_id, user_id).await {
        Ok(()) => HasilProses::Sukses(DevSettleDto {
            order_id: order_id.to_owned(),
            status: "settlement".to_owned(),
        }),
        Err(g) => gagal(g),
    }
}

/// Riwayat pesanan AI milik pengguna (`GET ai/billing/orders/me` lama):
/// `{ items: [...] }` lewat bagian order & pembayaran di berkas ini
/// (`daftar_order_ai_saya`).
pub async fn orders_me(user_id: u64) -> HasilProses<serde_json::Value> {
    match daftar_order_ai_saya(user_id).await {
        Ok(rows) => HasilProses::Sukses(serde_json::json!({ "items": rows })),
        Err(g) => gagal(g),
    }
}

// ---------------------------------------------------------------------------
// Pemenuhan order (dipanggil kontrak kernel via adaptor)
// ---------------------------------------------------------------------------

/// Penuhi satu order AI lunas — idempoten per `order_id`:
/// - `subscription`: perpanjang dari `max(expires_at, sekarang) + durasi`
///   (domain `hitung_perpanjangan`); order yang sudah terapan dilewati.
/// - `topup`: kredit ledger `purchase` sebesar `jumlah_bruto` IDR (dalam
///   mikro); entri dengan orderId sama dilewati.
pub async fn penuhi_order_ai(
    user_id: u64,
    order_id: &str,
    jenis: &str,
    item_id: &str,
    jumlah_bruto: i64,
    durasi_hari: i32,
) -> HasilProses<()> {
    match jenis {
        "subscription" => penuhi_langganan(user_id, order_id, durasi_hari).await,
        "topup" => penuhi_topup(user_id, order_id, item_id, jumlah_bruto).await,
        _ => gagal(Galat::baru(
            JenisGalat::TidakValid,
            format!("Jenis produk AI {jenis} tidak dikenal"),
        )),
    }
}

async fn penuhi_langganan(user_id: u64, order_id: &str, durasi_hari: i32) -> HasilProses<()> {
    let sekarang = sekarang();
    let lama = match langganan_pengguna(user_id).await {
        Ok(lama) => lama,
        Err(g) => return gagal(g),
    };
    let sudah = lama
        .as_ref()
        .is_some_and(|s| s.applied_order_ids.0.iter().any(|o| o == order_id));
    let Some(perpanjangan) = langganan_domain::hitung_perpanjangan(
        sekarang,
        lama.as_ref().map(|s| s.started_at),
        lama.as_ref().map(|s| s.expires_at),
        durasi_hari,
        sudah,
    ) else {
        return HasilProses::Sukses(());
    };
    let mut terapan: Vec<String> = lama.as_ref().map(|s| s.applied_order_ids.0.clone()).unwrap_or_default();
    terapan.push(order_id.to_owned());
    match lama {
        Some(mut baris) => {
            if let Err(e) = update!(baris {
                plan: PlanLangganan::Pro,
                status: StatusLangganan::Active,
                started_at: perpanjangan.mulai,
                expires_at: perpanjangan.berakhir,
                last_order_id: order_id.to_owned(),
                applied_order_ids: Json(terapan),
            })
            .await
            {
                return gagal(sistem(e));
            }
            HasilProses::Sukses(())
        }
        None => match create!(AiSubscription {
            user_id,
            plan: PlanLangganan::Pro,
            status: StatusLangganan::Active,
            started_at: perpanjangan.mulai,
            expires_at: perpanjangan.berakhir,
            last_order_id: order_id.to_owned(),
            applied_order_ids: Json(terapan),
        })
        .await
        {
            Ok(_) => HasilProses::Sukses(()),
            Err(e) => gagal(sistem(e)),
        },
    }
}

async fn penuhi_topup(user_id: u64, order_id: &str, item_id: &str, jumlah_bruto: i64) -> HasilProses<()> {
    // Idempoten: entri purchase untuk orderId ini sudah ada → lewati.
    let sudah_ada = match AiCreditLedger::first_where(
        AiCreditLedger::user_id.eq(user_id)
            & AiCreditLedger::order_id.eq(order_id.to_owned())
            & AiCreditLedger::reason.eq(AlasanLedger::Purchase),
    )
    .await
    {
        Ok(sudah) => sudah.is_some(),
        Err(e) => return gagal(sistem(e)),
    };
    if sudah_ada {
        return HasilProses::Sukses(());
    }
    match create!(AiCreditLedger {
        user_id,
        delta_micro: rupiah_ke_mikro(jumlah_bruto),
        reason: AlasanLedger::Purchase,
        order_id: order_id.to_owned(),
        note: item_id.to_owned(),
    })
    .await
    {
        Ok(_) => HasilProses::Sukses(()),
        Err(e) => gagal(sistem(e)),
    }
}

// ---------------------------------------------------------------------------
// Order & pembayaran AI (port jalur AI modul pembayaran LMS): checkout,
// Midtrans Snap/mock, webhook, pemenuhan ber-lease, invoice + antrean email.
// ---------------------------------------------------------------------------

fn tidak_valid(pesan: impl Into<String>) -> Galat {
    Galat::baru(JenisGalat::TidakValid, pesan)
}

fn tidak_berizin(pesan: impl Into<String>) -> Galat {
    Galat::baru(JenisGalat::TidakBerizin, pesan)
}

fn tidak_ada(pesan: impl Into<String>) -> Galat {
    Galat::baru(JenisGalat::TidakAda, pesan)
}

fn lease_baru() -> String {
    laravel::str::random(32)
}

fn menit_lagi(menit: i64) -> jiff::Timestamp {
    sekarang() + jiff::Span::new().minutes(menit)
}

fn detik_lagi(detik: i64) -> jiff::Timestamp {
    sekarang() + jiff::Span::new().seconds(detik)
}

fn enum_status(teks: &str) -> StatusBayar {
    StatusBayar::dari_str(teks).unwrap_or(StatusBayar::Pending)
}

fn escape_html(teks: &str) -> String {
    teks.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Konfigurasi gateway Midtrans (section config `Pembayaran` + app framework).
struct KonfigurasiPembayaran {
    server_key: String,
    sandbox: bool,
    mock_enabled: bool,
    produksi: bool,
    ai_app_url: String,
}

/// Teks section opsional yang sudah di-trim; kosong/hilang menjadi None.
fn teks_opsional(nilai: Option<&str>) -> Option<String> {
    nilai.map(str::trim).filter(|teks| !teks.is_empty()).map(str::to_owned)
}

fn konfigurasi() -> KonfigurasiPembayaran {
    let config = laravel::config();
    let pembayaran: &Pembayaran = config.section();
    let ai: &Ai = config.section();
    let produksi = config.app.env.is_production();
    let ai_app_url = teks_opsional(ai.app_url.as_deref())
        .unwrap_or_else(|| "http://localhost:5174".to_owned())
        .trim_end_matches('/')
        .to_owned();
    KonfigurasiPembayaran {
        server_key: pembayaran.server_key.trim().to_owned(),
        sandbox: pembayaran.sandbox,
        mock_enabled: !produksi && pembayaran.mock,
        produksi,
        ai_app_url,
    }
}

fn gateway_terkonfigurasi(cfg: &KonfigurasiPembayaran) -> bool {
    !cfg.server_key.is_empty() && !cfg.mock_enabled
}

fn galat_gateway() -> Galat {
    Galat::baru(
        JenisGalat::Sistem,
        "Gateway pembayaran belum dapat dihubungi. Coba lagi.",
    )
}

/// Buat transaksi Snap; mengembalikan (token, redirect_url).
async fn snap_buat(cfg: &KonfigurasiPembayaran, params: Value) -> Result<(String, String), Galat> {
    let basis = if cfg.sandbox {
        "https://app.sandbox.midtrans.com"
    } else {
        "https://app.midtrans.com"
    };
    let respons = client::post(format!("{basis}/snap/v1/transactions"))
        .basic_auth(&cfg.server_key, "")
        .timeout(Duration::from_secs(5))
        .json(params)
        .await
        .map_err(|_| galat_gateway())?;
    if !respons.successful() {
        return Err(galat_gateway());
    }
    let nilai: Value = respons.json().map_err(|_| galat_gateway())?;
    Ok((
        nilai["token"].as_str().unwrap_or("").to_owned(),
        nilai["redirect_url"].as_str().unwrap_or("").to_owned(),
    ))
}

pub struct MulaiCheckoutAi {
    pub user_id: u64,
    pub order_id: String,
    pub product_id: String,
    pub product_label: String,
    pub product_kind: String,
    pub product_amount: i64,
    pub gross_amount: i64,
}

#[derive(Clone, Debug)]
pub struct CheckoutAi {
    pub order_id: String,
    pub snap_token: String,
    pub redirect_url: String,
    pub gross_amount: i64,
    pub status: String,
}

/// Mulai checkout produk AI: simpan order pending, buat Snap bila gateway
/// terkonfigurasi (mode mock: tanpa token, dev-settle menyusul).
pub async fn mulai_checkout_ai(masuk: MulaiCheckoutAi) -> Result<CheckoutAi, Galat> {
    let jenis = periksa_checkout_ai(
        &masuk.order_id,
        &masuk.product_kind,
        masuk.product_amount,
        masuk.gross_amount,
    )?;
    let order_id = masuk.order_id.trim().to_owned();
    if let Some(_lama) = Order::query()
        .filter(Order::order_id.eq(order_id.clone()))
        .first()
        .await
        .map_err(sistem)?
    {
        return Err(Galat::baru(JenisGalat::Konflik, "Order sudah ada"));
    }
    let cfg = konfigurasi();
    let mut snap_token = String::new();
    let mut redirect_url = String::new();
    if gateway_terkonfigurasi(&cfg) && masuk.gross_amount > 0 {
        let pembeli = User::find(masuk.user_id).await.map_err(sistem)?;
        let url_selesai = format!("{}/ai/billing", cfg.ai_app_url);
        let mut nama_item = masuk.product_label.clone();
        nama_item.truncate(50);
        let params = json!({
            "transaction_details": { "order_id": order_id, "gross_amount": masuk.gross_amount },
            "item_details": [{
                "id": masuk.product_id,
                "price": masuk.gross_amount,
                "quantity": 1,
                "name": nama_item,
            }],
            "customer_details": {
                "first_name": pembeli.as_ref().map(|u| u.name.clone()).unwrap_or_else(|| "Pengguna".to_owned()),
                "email": pembeli.as_ref().map(|u| u.email.clone()).unwrap_or_default(),
            },
            "callbacks": { "finish": url_selesai, "error": url_selesai, "unfinish": url_selesai },
        });
        let (token, redirect) = snap_buat(&cfg, params).await?;
        snap_token = token;
        redirect_url = redirect;
    }
    create!(Order {
        user_id: masuk.user_id,
        product_id: masuk.product_id.clone(),
        product_label: masuk.product_label.clone(),
        product_kind: jenis.as_str(),
        product_amount: masuk.product_amount,
        order_id: order_id.clone(),
        gross_amount: masuk.gross_amount,
        snap_token: snap_token.clone(),
        redirect_url: redirect_url.clone(),
    })
    .await
    .map_err(sistem)?;
    Ok(CheckoutAi {
        order_id,
        snap_token,
        redirect_url,
        gross_amount: masuk.gross_amount,
        status: StatusBayar::Pending.as_str().to_owned(),
    })
}

/// Dev-settle order AI (mode mock): settlement + pemenuhan.
pub async fn selesaikan_order_ai_manual(order_id: &str, user_id: u64) -> Result<(), Galat> {
    let cfg = konfigurasi();
    if gateway_terkonfigurasi(&cfg) || cfg.produksi {
        return Err(tidak_valid("Endpoint pengembangan hanya untuk mode mock"));
    }
    let order = Order::query()
        .filter(Order::order_id.eq(order_id.to_owned()))
        .first()
        .await
        .map_err(sistem)?
        .ok_or_else(|| tidak_ada("Pesanan tidak ditemukan"))?;
    if order.user_id != user_id {
        return Err(tidak_berizin("Pesanan bukan milik Anda"));
    }
    if enum_status(&order.status) == StatusBayar::Settlement {
        return terapkan_pemenuhan(&order).await;
    }
    if enum_status(&order.status) != StatusBayar::Pending {
        return Ok(());
    }
    let mut ubahan = order.clone();
    let settled_baru = Some(sekarang());
    update!(ubahan {
        status: StatusBayar::Settlement.as_str(),
        settled_at: settled_baru,
        payment_type: "mock",
        fulfillment_pending: true,
    })
    .await
    .map_err(sistem)?;
    ubahan.status = StatusBayar::Settlement.as_str().to_owned();
    ubahan.settled_at = settled_baru;
    ubahan.payment_type = "mock".to_owned();
    ubahan.fulfillment_pending = true;
    terapkan_pemenuhan(&ubahan).await
}

#[derive(Clone, Debug)]
pub struct NotifikasiMasuk {
    pub order_id: String,
    pub status_code: String,
    pub gross_amount: String,
    pub signature_key: String,
    pub transaction_status: String,
    pub fraud_status: Option<String>,
    pub payment_type: Option<String>,
}

impl NotifikasiMasuk {
    fn fakta(&self) -> FaktaNotifikasi<'_> {
        FaktaNotifikasi {
            transaction_status: &self.transaction_status,
            status_code: &self.status_code,
            fraud_status: self.fraud_status.as_deref(),
        }
    }

    fn payload_json(&self) -> Value {
        json!({
            "order_id": self.order_id,
            "status_code": self.status_code,
            "gross_amount": self.gross_amount,
            "signature_key": self.signature_key,
            "transaction_status": self.transaction_status,
            "fraud_status": self.fraud_status,
            "payment_type": self.payment_type,
        })
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct HasilWebhook {
    pub handled: bool,
    pub reason: Option<String>,
}

/// Webhook gateway publik untuk order AI (`orderId` berawalan `ai-`):
/// verifikasi tanda tangan, cocokkan nominal, transisi status, lalu pemenuhan.
pub async fn tangani_webhook_ai(body: &NotifikasiMasuk) -> Result<HasilWebhook, Galat> {
    let cfg = konfigurasi();
    if !verifikasi_tanda_tangan(
        &body.order_id,
        &body.status_code,
        &body.gross_amount,
        &body.signature_key,
        &cfg.server_key,
    ) {
        return Err(tidak_berizin("Signature webhook tidak valid"));
    }
    let Some(order) = Order::query()
        .filter(Order::order_id.eq(body.order_id.clone()))
        .first()
        .await
        .map_err(sistem)?
    else {
        return Ok(HasilWebhook {
            handled: false,
            reason: Some("order AI tidak dikenal".to_owned()),
        });
    };
    if !nominal_cocok(&body.gross_amount, order.gross_amount) {
        return Err(tidak_valid("Nominal pembayaran tidak sesuai pesanan"));
    }
    let fakta = body.fakta();
    let Some(mapped) = petakan_status(&fakta) else {
        return Ok(HasilWebhook {
            handled: false,
            reason: Some(format!("status {} diabaikan", fakta.transaction_status)),
        });
    };
    let saat_ini = enum_status(&order.status);
    if saat_ini == StatusBayar::Settlement && mapped == StatusBayar::Settlement {
        terapkan_pemenuhan(&order).await?;
        return Ok(HasilWebhook {
            handled: true,
            reason: None,
        });
    }
    if boleh_transisi(saat_ini, mapped) {
        let status_baru = mapped.as_str().to_owned();
        let tipe_baru = body.payment_type.clone().unwrap_or_else(|| order.payment_type.clone());
        let payload_baru = Some(Json(body.payload_json()));
        let settled_baru = if mapped == StatusBayar::Settlement {
            Some(order.settled_at.unwrap_or_else(sekarang))
        } else {
            order.settled_at
        };
        let pending_baru = mapped == StatusBayar::Settlement || order.fulfillment_pending;
        let mut ubahan = order.clone();
        update!(ubahan {
            status: status_baru.clone(),
            payment_type: tipe_baru.clone(),
            webhook_payload: payload_baru.clone(),
            settled_at: settled_baru,
            fulfillment_pending: pending_baru,
        })
        .await
        .map_err(sistem)?;
        ubahan.status = status_baru;
        ubahan.payment_type = tipe_baru;
        ubahan.webhook_payload = payload_baru;
        ubahan.settled_at = settled_baru;
        ubahan.fulfillment_pending = pending_baru;
        if mapped == StatusBayar::Settlement {
            terapkan_pemenuhan(&ubahan).await?;
        }
    }
    Ok(HasilWebhook {
        handled: true,
        reason: None,
    })
}

/// Selesaikan pemenuhan order AI (idempoten via lease), lalu invoice.
async fn terapkan_pemenuhan(order: &Order) -> Result<(), Galat> {
    if order.fulfillment_pending {
        let fresh = Order::find(order.id)
            .await
            .map_err(sistem)?
            .ok_or_else(|| tidak_ada("Pesanan tidak ditemukan"))?;
        if fresh.fulfillment_pending {
            if !boleh_klaim_pemenuhan(StatusBayar::Settlement, true, fresh.fulfillment_lease_until, sekarang()) {
                return Err(Galat::baru(
                    JenisGalat::KunciSibuk,
                    "Pembayaran sedang diproses; ulangi notifikasi",
                ));
            }
            let lease = lease_baru();
            let sampai = menit_lagi(LEASE_PEMENUHAN_MENIT);
            let mut acuan = fresh.clone();
            update!(acuan {
                fulfillment_lease: Some(lease.clone()),
                fulfillment_lease_until: Some(sampai),
            })
            .await
            .map_err(sistem)?;
            let hasil_penuhi = terapkan_pemenuhan_ai(&fresh).await;
            match hasil_penuhi {
                Ok(()) => {
                    let mut selesai = fresh.clone();
                    update!(selesai {
                        fulfillment_pending: false,
                        fulfillment_lease: None::<String>,
                        fulfillment_lease_until: None::<jiff::Timestamp>,
                    })
                    .await
                    .map_err(sistem)?;
                }
                Err(galat) => {
                    let mut bersih = fresh.clone();
                    let _ = update!(bersih {
                        fulfillment_lease: None::<String>,
                        fulfillment_lease_until: None::<jiff::Timestamp>,
                    })
                    .await;
                    return Err(galat);
                }
            }
        }
    }
    let pembeli = User::find(order.user_id)
        .await
        .map_err(sistem)?
        .ok_or_else(|| Galat::baru(JenisGalat::Sistem, "Data invoice belum tersedia"))?;
    let settled_at = order
        .settled_at
        .ok_or_else(|| Galat::baru(JenisGalat::Sistem, "Data invoice belum tersedia"))?;
    terbitkan_invoice(InvoiceMasuk {
        order_id: order.order_id.clone(),
        user_id: order.user_id,
        buyer_name: pembeli.name.clone(),
        buyer_email: pembeli.email.clone(),
        item_title: if order.product_label.is_empty() {
            order.product_id.clone()
        } else {
            order.product_label.clone()
        },
        amount: order.gross_amount,
        discount_amount: 0,
        payment_type: if order.payment_type.is_empty() {
            "Midtrans".to_owned()
        } else {
            order.payment_type.clone()
        },
        paid_at: settled_at,
        mock: order.payment_type == "mock",
    })
    .await?;
    Ok(())
}

/// Penuhi order AI langsung di modul ini (tidak ada kontrak lintas modul —
/// satu pemilik data). Idempotensi dijaga lease + status fulfillment di sini
/// dan `applied_order_ids` di sisi langganan/topup. Semantik snapshot
/// ai_orders (paritas applySettlement lama): untuk subscription
/// product_amount = duration_days rencana saat checkout; untuk topup
/// product_amount = nominal saldo yang dikreditkan (bukan gross_amount yang
/// bisa berbeda bila price != amount, mis. promo). Top-up custom:
/// amount == gross == nominal, jadi tetap benar.
async fn terapkan_pemenuhan_ai(order: &Order) -> Result<(), Galat> {
    let jenis = JenisProdukAi::dari_str(&order.product_kind).unwrap_or(JenisProdukAi::Topup);
    let jumlah_bruto = match jenis {
        JenisProdukAi::Topup => order.product_amount,
        JenisProdukAi::Subscription => order.gross_amount,
    };
    match penuhi_order_ai(
        order.user_id,
        &order.order_id,
        jenis.as_str(),
        &order.product_id,
        jumlah_bruto,
        durasi_hari_ai(jenis, order.product_amount),
    )
    .await
    {
        HasilProses::Sukses(()) | HasilProses::DenganPeringatan { .. } => Ok(()),
        HasilProses::Gagal(galat) => Err(galat),
    }
}

/// Ringkasan satu order AI milik pengguna (padanan baris `ordersMine` lama).
#[derive(Clone, Debug, Serialize)]
pub struct OrderAiRingkas {
    pub id: u64,
    #[serde(rename = "productId")]
    pub product_id: String,
    #[serde(rename = "orderId")]
    pub order_id: String,
    #[serde(rename = "invoiceNumber", skip_serializing_if = "Option::is_none")]
    pub invoice_number: Option<String>,
    #[serde(rename = "grossAmount")]
    pub gross_amount: i64,
    pub status: String,
    #[serde(rename = "paymentType", skip_serializing_if = "Option::is_none")]
    pub payment_type: Option<String>,
    #[serde(rename = "settledAt", skip_serializing_if = "Option::is_none")]
    pub settled_at: Option<jiff::Timestamp>,
    #[serde(rename = "createdAt")]
    pub created_at: jiff::Timestamp,
}

/// Riwayat order AI milik pengguna (maks 20, terbaru dulu) + nomor invoice
/// bila sudah terbit. API publik `orders_me`.
pub async fn daftar_order_ai_saya(user_id: u64) -> Result<Vec<OrderAiRingkas>, Galat> {
    let rows = Order::query()
        .filter(Order::user_id.eq(user_id))
        .order_by(Order::created_at.desc())
        .order_by(Order::id.desc())
        .limit(20)
        .get()
        .await
        .map_err(sistem)?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let order_ids: Vec<String> = rows.iter().map(|r| r.order_id.clone()).collect();
    let nomor = Invoice::query()
        .filter(Invoice::order_id.is_in(order_ids))
        .get()
        .await
        .map_err(sistem)?
        .into_iter()
        .map(|inv| (inv.order_id, inv.number))
        .collect::<HashMap<_, _>>();
    Ok(rows
        .into_iter()
        .map(|r| {
            let nomor = nomor.get(&r.order_id).cloned();
            OrderAiRingkas {
                id: r.id,
                product_id: r.product_id,
                order_id: r.order_id,
                invoice_number: nomor,
                gross_amount: r.gross_amount,
                status: r.status,
                payment_type: if r.payment_type.is_empty() {
                    None
                } else {
                    Some(r.payment_type)
                },
                settled_at: r.settled_at,
                created_at: r.created_at,
            }
        })
        .collect())
}

// ---------------------------------------------------------------------------
// Invoice: terbit idempoten, antrean email, PDF
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct InvoiceMasuk {
    pub order_id: String,
    pub user_id: u64,
    pub buyer_name: String,
    pub buyer_email: String,
    pub item_title: String,
    pub amount: i64,
    pub discount_amount: i64,
    pub payment_type: String,
    pub paid_at: jiff::Timestamp,
    pub mock: bool,
}

/// Terbitkan invoice lunas secara idempoten (satu per order_id) dan picu
/// pengiriman email best-effort di latar belakang.
pub async fn terbitkan_invoice(masuk: InvoiceMasuk) -> Result<Invoice, Galat> {
    let invoice = match Invoice::query()
        .filter(Invoice::order_id.eq(masuk.order_id.clone()))
        .first()
        .await
        .map_err(sistem)?
    {
        Some(sudah) => sudah,
        None => create!(Invoice {
            order_id: masuk.order_id.clone(),
            number: nomor_invoice(&masuk.order_id),
            user_id: masuk.user_id,
            buyer_name: masuk.buyer_name.clone(),
            buyer_email: masuk.buyer_email.clone(),
            item_title: masuk.item_title.clone(),
            amount: masuk.amount,
            discount_amount: masuk.discount_amount,
            payment_type: masuk.payment_type.clone(),
            paid_at: masuk.paid_at,
            mock: masuk.mock,
            email_retry_at: waktu_epoch(),
        })
        .await
        .map_err(sistem)?,
    };
    let order_id = invoice.order_id.clone();
    let _handle = laravel::task::spawn(async move {
        let _ = kirim_email_invoice(&order_id).await;
    });
    Ok(invoice)
}

async fn ambil_invoice_berdasarkan_order(order_id: &str) -> Result<Option<Invoice>, Galat> {
    Invoice::query()
        .filter(Invoice::order_id.eq(order_id.to_owned()))
        .first()
        .await
        .map_err(sistem)
}

/// Klaim satu email invoice: belum terkirim, retry lewat, lease 5 menit.
/// ponytail: klaim baca-then-tulis belum atomik; upgrade: update kondisional.
pub async fn klaim_email_invoice(order_id: &str) -> Result<Option<Invoice>, Galat> {
    let Some(invoice) = ambil_invoice_berdasarkan_order(order_id).await? else {
        return Ok(None);
    };
    if !boleh_klaim_email(invoice.emailed_at, invoice.email_retry_at, sekarang()) {
        return Ok(None);
    }
    let lease = Some(lease_baru());
    let retry_baru = menit_lagi(LEASE_EMAIL_MENIT);
    let mut mutasi = invoice.clone();
    update!(mutasi {
        email_lease: lease.clone(),
        email_retry_at: retry_baru,
    })
    .await
    .map_err(sistem)?;
    mutasi.email_lease = lease;
    mutasi.email_retry_at = retry_baru;
    Ok(Some(mutasi))
}

/// Tandai email invoice terkirim (hanya bila lease masih milik pemanggil).
pub async fn tandai_email_terkirim(order_id: &str, lease: &str) -> Result<(), Galat> {
    let Some(invoice) = ambil_invoice_berdasarkan_order(order_id).await? else {
        return Ok(());
    };
    if invoice.email_lease.as_deref() != Some(lease) {
        return Ok(());
    }
    let kini = sekarang();
    let mut mutasi = invoice.clone();
    update!(mutasi {
        emailed_at: Some(kini),
        email_lease: None::<String>,
    })
    .await
    .map_err(sistem)?;
    Ok(())
}

/// Tandai email invoice gagal: retry lagi 60 detik, lease dilepas.
pub async fn tandai_email_gagal(order_id: &str, lease: &str) -> Result<(), Galat> {
    let Some(invoice) = ambil_invoice_berdasarkan_order(order_id).await? else {
        return Ok(());
    };
    if invoice.email_lease.as_deref() != Some(lease) {
        return Ok(());
    }
    let retry_baru = detik_lagi(ULANG_EMAIL_DETIK);
    let mut mutasi = invoice.clone();
    update!(mutasi {
        email_retry_at: retry_baru,
        email_lease: None::<String>,
    })
    .await
    .map_err(sistem)?;
    Ok(())
}

fn data_pdf(invoice: &Invoice) -> DataInvoicePdf {
    DataInvoicePdf {
        nomor: invoice.number.clone(),
        order_id: invoice.order_id.clone(),
        nama_pembeli: invoice.buyer_name.clone(),
        email_pembeli: invoice.buyer_email.clone(),
        judul_item: invoice.item_title.clone(),
        jumlah: invoice.amount,
        diskon: invoice.discount_amount,
        metode: invoice.payment_type.clone(),
        label_tanggal: invoice.paid_at.to_string(),
        mock: invoice.mock,
    }
}

/// Kirim satu email invoice (klaim lease; gagal -> retry 60 detik).
pub async fn kirim_email_invoice(order_id: &str) -> Result<(), Galat> {
    let Some(invoice) = klaim_email_invoice(order_id).await? else {
        return Ok(());
    };
    let lease = invoice.email_lease.clone().unwrap_or_default();
    let pdf = render_pdf(&data_pdf(&invoice));
    let subjek = format!(
        "{}Pembayaran berhasil - {}",
        if invoice.mock { "[SIMULASI] " } else { "" },
        invoice.number
    );
    let isi = format!(
        "<div style=\"font-family:Arial,sans-serif;max-width:560px;margin:auto;color:#12233b\">\
         <h1 style=\"color:#2f57ef\">MediVista AI</h1><h2>Pembayaran berhasil</h2>\
         <p>Halo {},</p><p>Pembayaran <strong>{}</strong> telah dikonfirmasi.</p>\
         <p>Nomor invoice: <strong>{}</strong><br>Nomor pesanan: {}<br>\
         Total dibayar: <strong>{}</strong><br>Status: <strong>{}</strong></p>\
         <p>Invoice PDF terlampir. Anda juga dapat mengunduhnya dari riwayat transaksi.</p></div>",
        escape_html(&invoice.buyer_name),
        escape_html(&invoice.item_title),
        escape_html(&invoice.number),
        escape_html(&invoice.order_id),
        format_rupiah(invoice.amount),
        if invoice.mock { "LUNAS - SIMULASI" } else { "LUNAS" },
    );
    let lampiran = Attachment::from_bytes(pdf, format!("{}.pdf", invoice.number)).content_type("application/pdf");
    let hasil = mail::to(invoice.buyer_email.clone())
        .send(Message::new().subject(subjek).html(isi).attach(lampiran))
        .await;
    match hasil {
        Ok(_) => tandai_email_terkirim(order_id, &lease).await,
        Err(galat) => {
            let _ = tandai_email_gagal(order_id, &lease).await;
            Err(Galat::baru(JenisGalat::Sistem, galat.to_string()))
        }
    }
}

/// Invoice yang emailnya belum terkirim dan sudah due untuk dicoba lagi.
pub async fn daftar_email_invoice_tertunda(limit: u64) -> Result<Vec<Invoice>, Galat> {
    Invoice::query()
        .filter(Invoice::emailed_at.is_null() & Invoice::email_retry_at.le(sekarang()))
        .order_by(Invoice::email_retry_at.asc())
        .order_by(Invoice::id.asc())
        .limit(limit.clamp(1, 100))
        .get()
        .await
        .map_err(sistem)
}

/// Pindai antrean email invoice (titik masuk scheduler).
pub async fn kirim_email_invoice_tertunda(limit: u64) -> Result<u64, Galat> {
    let rows = daftar_email_invoice_tertunda(limit).await?;
    let mut terkirim = 0u64;
    for row in rows {
        if kirim_email_invoice(&row.order_id).await.is_ok() {
            terkirim += 1;
        }
    }
    Ok(terkirim)
}

/// Bytes PDF invoice untuk pemilik/admin; mengembalikan (nama berkas, bytes).
pub async fn pdf_invoice(order_id: &str, user_id: u64, admin: bool) -> Result<(String, Vec<u8>), Galat> {
    let invoice = ambil_invoice_berdasarkan_order(order_id)
        .await?
        .filter(|inv| admin || inv.user_id == user_id)
        .ok_or_else(|| tidak_ada("Invoice tidak ditemukan"))?;
    let nama = format!("{}.pdf", invoice.number);
    Ok((nama, render_pdf(&data_pdf(&invoice))))
}
