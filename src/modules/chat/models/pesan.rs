use laravel::db::{self, Json};
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Peran satu pesan dalam sesi (kolom `role`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PeranPesan {
    #[default]
    User,
    Assistant,
}

impl PeranPesan {
    /// Teks peran di kolom/DTO (`"user"`, `"assistant"`).
    pub fn sebagai_str(&self) -> &'static str {
        match self {
            PeranPesan::User => "user",
            PeranPesan::Assistant => "assistant",
        }
    }
}

/// Lampiran pesan: hanya nama dan ukuran advisori (paritas skema lama —
/// berkas asli tidak disimpan modul ai).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, db::Json)]
pub struct Lampiran {
    pub name: String,
    pub size: u64,
}

/// Satu pesan dalam sesi (tabel `ai_messages`; dulu subdokumen `messages[]`).
#[model]
pub struct AiMessage {
    pub id: u64,
    pub session_id: u64,
    #[default]
    pub role: PeranPesan,
    pub text: String,
    pub attachments: Option<Json<Vec<Lampiran>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
