use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Tool AI pemilik sesi. Teks serialisasi = nilai kolom `tool`
/// (`"documents"` / `"medical"`), sama dengan enum domain lama.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ToolAi {
    #[default]
    Documents,
    Medical,
}

impl ToolAi {
    /// Teks tool di kolom/DTO (`"documents"`, `"medical"`).
    pub fn sebagai_str(&self) -> &'static str {
        match self {
            ToolAi::Documents => "documents",
            ToolAi::Medical => "medical",
        }
    }

    /// Padanan enum model dari teks tool; teks asing menjadi `None`.
    pub fn dari_str(teks: &str) -> Option<Self> {
        match teks {
            "documents" => Some(ToolAi::Documents),
            "medical" => Some(ToolAi::Medical),
            _ => None,
        }
    }
}

/// Sesi percakapan AI milik satu pengguna (tabel `ai_sessions`).
#[model]
pub struct AiSession {
    pub id: u64,
    pub user_id: u64,
    pub tool: ToolAi,
    #[default]
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
