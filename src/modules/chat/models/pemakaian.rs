use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

/// Rekap pemakaian harian per pengguna untuk kuota gratis dan statistik
/// (tabel `ai_usage_daily`, unik `(user_id, date)` — tanpa `updated_at`).
#[model(table = "ai_usage_daily")]
pub struct AiUsageDaily {
    pub id: u64,
    pub user_id: u64,
    /// Tanggal UTC hari pemakaian.
    pub date: Date,
    #[default]
    pub user_messages: u64,
    #[default]
    pub tokens_used: u64,
    #[default]
    pub input_tokens: u64,
    #[default]
    pub output_tokens: u64,
    #[default]
    pub cache_tokens: u64,
    /// Biaya terpakai hari ini dalam mikro-IDR.
    #[default]
    pub cost_used_micro: i64,
    pub created_at: Timestamp,
}
