//! Handler billing AI: usage, products, pricing (admin), orders/me, checkout,
//! dev-settle, dan webhook gateway (publik).

use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::json;

use super::super::actions;
use super::super::domain::harga as harga_domain;
use super::hasil;
use crate::modules::akun::models::User;

/// Masukan checkout (padanan `aiCheckoutSchema` lama).
#[laravel::input]
#[validate(authenticated)]
pub struct CheckoutMasuk {
    #[serde(rename = "productId")]
    #[validate(required, min_length(2), max_length(40))]
    pub product_id: String,
    #[validate(min_value(1))]
    pub amount: Option<i64>,
}

/// Masukan dev-settle (padanan `aiDevSettleSchema` lama).
#[laravel::input]
#[validate(authenticated)]
pub struct DevSettleMasuk {
    #[serde(rename = "orderId")]
    #[validate(required, min_length(4), max_length(120))]
    pub order_id: String,
}

/// Satu paket topup pada masukan harga (padanan `topupProductSchema` lama).
#[laravel::input]
pub struct TopupMasuk {
    #[validate(required, min_length(2), max_length(40))]
    pub id: String,
    #[validate(required, min_length(1), max_length(80))]
    pub label: String,
    #[validate(min_value(0))]
    pub amount: i64,
    #[validate(min_value(0))]
    pub price: i64,
}

/// Satu paket langganan pada masukan harga (padanan `subscriptionPlanSchema` lama).
#[laravel::input]
pub struct PlanMasuk {
    #[validate(required, min_length(2), max_length(40))]
    pub id: String,
    #[validate(required, min_length(1), max_length(80))]
    pub label: String,
    #[serde(rename = "durationDays")]
    #[validate(min_value(1))]
    pub duration_days: i64,
    #[validate(min_value(0))]
    pub price: i64,
    #[serde(rename = "originalPrice")]
    pub original_price: Option<i64>,
    #[serde(rename = "discountLabel")]
    #[validate(max_length(60))]
    pub discount_label: Option<String>,
}

/// Masukan ubah harga PUT (padanan `aiPricingUpdateSchema` lama; semua
/// field opsional — yang hadir saja diubah).
#[laravel::input]
#[validate(authenticated)]
pub struct UbahHarga {
    #[validate(min_length(1), max_length(10))]
    pub currency: Option<String>,
    #[serde(rename = "inputPer1M")]
    #[validate(min_value(0))]
    pub input_per_1m: Option<u64>,
    #[serde(rename = "outputPer1M")]
    #[validate(min_value(0))]
    pub output_per_1m: Option<u64>,
    #[serde(rename = "cachePer1M")]
    #[validate(min_value(0))]
    pub cache_per_1m: Option<u64>,
    #[serde(rename = "topupProducts")]
    pub topup_products: Option<Vec<TopupMasuk>>,
    #[serde(rename = "minTopupAmount")]
    #[validate(min_value(0))]
    pub min_topup_amount: Option<u64>,
    #[serde(rename = "subscriptionPlans")]
    pub subscription_plans: Option<Vec<PlanMasuk>>,
    #[serde(rename = "taxPercent")]
    #[validate(min_value(0), max_value(100))]
    pub tax_percent: Option<f64>,
}

/// `GET /ai/billing/usage` (terautentikasi).
pub async fn usage(Authenticated(aktor): Authenticated<User>) -> laravel::Result<Json<actions::UsageDto>> {
    Ok(Json(hasil(actions::usage_pengguna(aktor.id).await)?))
}

/// `GET /ai/billing/products` (terautentikasi).
pub async fn products(Authenticated(_aktor): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    let produk = hasil(actions::daftar_produk().await)?;
    Ok(Json(json!({ "items": produk })))
}

/// `GET /ai/billing/pricing` (admin ditegakkan di actions).
pub async fn ambil_pricing(Authenticated(aktor): Authenticated<User>) -> laravel::Result<Json<actions::HargaDto>> {
    Ok(Json(hasil(actions::ambil_harga(aktor.role.sebagai_str()).await)?))
}

/// `PUT /ai/billing/pricing` (admin ditegakkan di actions).
pub async fn ubah_pricing(
    Authenticated(aktor): Authenticated<User>,
    Valid(form): Valid<UbahHarga>,
) -> laravel::Result<Json<actions::HargaDto>> {
    Ok(Json(hasil(
        actions::ubah_harga(
            aktor.role.sebagai_str(),
            actions::UbahHargaMasuk {
                currency: form.currency.clone(),
                input_per_1m: form.input_per_1m,
                output_per_1m: form.output_per_1m,
                cache_per_1m: form.cache_per_1m,
                topup_products: form.topup_products.map(|daftar| {
                    daftar
                        .into_iter()
                        .map(|p| harga_domain::ProdukTopup {
                            id: p.id,
                            label: p.label,
                            amount: p.amount,
                            price: p.price,
                        })
                        .collect()
                }),
                min_topup_amount: form.min_topup_amount,
                subscription_plans: form.subscription_plans.map(|daftar| {
                    daftar
                        .into_iter()
                        .map(|p| harga_domain::ProdukLangganan {
                            id: p.id,
                            label: p.label,
                            duration_days: p.duration_days,
                            price: p.price,
                            original_price: p.original_price,
                            discount_label: p.discount_label,
                        })
                        .collect()
                }),
                tax_percent: form.tax_percent,
            },
        )
        .await,
    )?))
}

/// `GET /ai/billing/orders/me` (terautentikasi; baca lewat API publik
/// pembayaran — lihat `actions::orders_me`).
pub async fn orders_me(Authenticated(aktor): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    Ok(Json(hasil(actions::orders_me(aktor.id).await)?))
}

/// `POST /ai/billing/checkout` (terautentikasi).
pub async fn checkout(
    Authenticated(aktor): Authenticated<User>,
    Valid(form): Valid<CheckoutMasuk>,
) -> laravel::Result<Json<actions::CheckoutDto>> {
    Ok(Json(hasil(
        actions::checkout(
            aktor.id,
            actions::CheckoutMasuk {
                product_id: form.product_id.clone(),
                amount: form.amount,
            },
        )
        .await,
    )?))
}

/// `POST /ai/billing/dev-settle` (terautentikasi): delegasi tipis ke
/// `selesaikan_order_ai_manual` (mode mock/dev).
pub async fn dev_settle(
    Authenticated(aktor): Authenticated<User>,
    Valid(form): Valid<DevSettleMasuk>,
) -> laravel::Result<Json<actions::DevSettleDto>> {
    Ok(Json(hasil(actions::dev_settle(aktor.id, &form.order_id).await)?))
}

/// Masukan webhook gateway (padanan `WebhookMasuk` pembayaran LMS).
#[laravel::input]
#[validate(anyone)]
pub struct WebhookMasuk {
    #[validate(required, min_length(1))]
    pub order_id: String,
    #[validate(required, min_length(1), max_length(16))]
    pub status_code: String,
    #[validate(required, min_length(1), max_length(24))]
    pub gross_amount: String,
    #[validate(required, min_length(8))]
    pub signature_key: String,
    #[validate(required, min_length(1))]
    pub transaction_status: String,
    pub fraud_status: Option<String>,
    pub payment_type: Option<String>,
}

/// `POST /ai/billing/webhook` (publik): tanda tangan diverifikasi di actions.
pub async fn webhook(Valid(form): Valid<WebhookMasuk>) -> laravel::Result<Json<actions::HasilWebhook>> {
    let hasil = actions::tangani_webhook_ai(&actions::NotifikasiMasuk {
        order_id: form.order_id,
        status_code: form.status_code,
        gross_amount: form.gross_amount,
        signature_key: form.signature_key,
        transaction_status: form.transaction_status,
        fraud_status: form.fraud_status,
        payment_type: form.payment_type,
    })
    .await
    .map_err(crate::adaptor::galat::ke_galat_framework)?;
    Ok(Json(hasil))
}
