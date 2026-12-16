use laravel::db::Json;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Paket langganan (kolom `plan`; saat ini hanya `pro`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PlanLangganan {
    #[default]
    Pro,
}

/// Status hidup langganan (kolom `status`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StatusLangganan {
    #[default]
    Active,
    Expired,
}

impl StatusLangganan {
    /// Teks status di kolom (`"active"`, `"expired"`).
    pub fn sebagai_str(&self) -> &'static str {
        match self {
            StatusLangganan::Active => "active",
            StatusLangganan::Expired => "expired",
        }
    }
}

/// Langganan Pro AI per pengguna — satu baris per user, diperpanjang tiap
/// order lunas (tabel `ai_subscriptions`).
#[model]
pub struct AiSubscription {
    pub id: u64,
    pub user_id: u64,
    #[default]
    pub plan: PlanLangganan,
    #[default]
    pub status: StatusLangganan,
    pub started_at: Timestamp,
    pub expires_at: Timestamp,
    #[default]
    pub last_order_id: String,
    /// Daftar `orderId` yang sudah diterapkan (idempotensi fulfillment).
    #[default]
    pub applied_order_ids: Json<Vec<String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
