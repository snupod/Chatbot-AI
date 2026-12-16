use laravel::model::model;
use laravel::time::Timestamp;

/// Pengaturan harga AI singleton (`key = 'default'`): tarif per 1M token
/// dan minimum top-up (tabel `ai_pricing_settings`). Paket top-up dan
/// paket langganan dulu tertanam di sini, kini tabel terpisah di bawah.
#[model]
pub struct AiPricingSettings {
    pub id: u64,
    #[default]
    pub key: String,
    #[default]
    pub currency: String,
    /// Tarif per 1.000.000 token input (IDR).
    #[default]
    pub input_per_1m: u64,
    /// Tarif per 1.000.000 token output (IDR).
    #[default]
    pub output_per_1m: u64,
    /// Tarif per 1.000.000 token cache (IDR).
    #[default]
    pub cache_per_1m: u64,
    /// Nominal minimum top-up saldo custom (IDR).
    #[default]
    pub min_topup_amount: u64,
    /// Persentase pajak langganan (0 = tanpa pajak).
    #[default]
    pub tax_percent: f64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Paket top-up saldo (tabel `ai_topup_products`, milik pengaturan harga).
#[model]
pub struct AiTopupProduct {
    pub id: u64,
    pub settings_id: u64,
    /// Id produk teks lama (mis. `topup_25k`).
    pub product_id: String,
    pub label: String,
    /// Nominal saldo (IDR) yang ditambahkan.
    pub amount: u64,
    /// Harga bayar (IDR).
    pub price: u64,
    /// Urutan tampil.
    #[default]
    pub urutan: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Paket langganan Pro (tabel `ai_subscription_plans`, milik pengaturan harga).
#[model]
pub struct AiSubscriptionPlan {
    pub id: u64,
    pub settings_id: u64,
    /// Id paket teks lama (mis. `pro_monthly`).
    pub plan_id: String,
    pub label: String,
    /// Durasi langganan (hari).
    pub duration_days: i64,
    /// Harga subtotal sebelum pajak (IDR).
    pub price: u64,
    /// Harga sebelum diskon/coret (IDR), untuk tampilan.
    pub original_price: Option<u64>,
    /// Label diskon/promo.
    pub discount_label: Option<String>,
    /// Urutan tampil.
    #[default]
    pub urutan: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
