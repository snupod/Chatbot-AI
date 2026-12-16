use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Alasan satu entri ledger. `refund-race` adalah nilai nyata service lama
/// (entri kompensasi debit paralel) yang kini resmi masuk enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AlasanLedger {
    Purchase,
    Consume,
    Adjust,
    #[serde(rename = "refund-race")]
    RefundRace,
}

impl AlasanLedger {
    /// Teks alasan di kolom (`"purchase"`, `"consume"`, `"adjust"`,
    /// `"refund-race"`).
    pub fn sebagai_str(&self) -> &'static str {
        match self {
            AlasanLedger::Purchase => "purchase",
            AlasanLedger::Consume => "consume",
            AlasanLedger::Adjust => "adjust",
            AlasanLedger::RefundRace => "refund-race",
        }
    }
}

/// Entri buku besar saldo AI: saldo pengguna = Σ `delta_micro`
/// (tabel `ai_credit_ledger`).
#[model(table = "ai_credit_ledger")]
pub struct AiCreditLedger {
    pub id: u64,
    pub user_id: u64,
    /// Perubahan saldo dalam mikro-IDR (positif = beli, negatif = pakai).
    pub delta_micro: i64,
    pub reason: AlasanLedger,
    #[default]
    pub order_id: String,
    #[default]
    pub note: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
