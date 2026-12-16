//! Model token API bearer milik modul identitas (tabel `api_tokens`).
//!
//! Token login kredensial untuk klien eksternal: hanya `token_hash` yang
//! disimpan; token asli dikembalikan sekali saat diterbitkan. Aturannya di
//! `domain::token_api`; pemeriksaan per-request di `guard::ApiTokens`.

use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ApiToken {
    pub id: u64,
    pub user_id: u64,
    /// Label klien pemilik token, bawaan `ai-web`.
    #[default]
    pub name: String,
    /// HMAC-SHA256 token asli; token asli tidak pernah disimpan.
    pub token_hash: String,
    /// Terakhir dipakai (disentuh guard paling rapat tiap 60 detik).
    pub last_used_at: Option<Timestamp>,
    /// Batas hidup token; null = hidup sampai dicabut.
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
