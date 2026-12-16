use laravel::config::Section;

/// Konfigurasi relay AI eksternal modul ai (URL endpoint lengkap + API key per tool).
#[derive(Debug, Clone, Section)]
pub struct Ai {
    /// URL aplikasi AI untuk callback finish billing dan redirect SSO.
    #[env("AI_APP_URL")]
    pub app_url: Option<String>,
    #[env("AI_DOCUMENTS_BASE_URL")]
    pub documents_base_url: Option<String>,
    #[env("AI_DOCUMENTS_API_KEY")]
    pub documents_api_key: Option<String>,
    #[env("AI_MEDICAL_BASE_URL")]
    pub medical_base_url: Option<String>,
    #[env("AI_MEDICAL_API_KEY")]
    pub medical_api_key: Option<String>,
    /// Batas waktu relay dalam milidetik; tak terisi jatuh ke 120000 di modul.
    #[env("AI_SERVICE_TIMEOUT_MS")]
    pub service_timeout_ms: Option<u64>,
    /// Kuota pesan gratis harian; tak terisi jatuh ke bawaan domain di modul.
    #[env("AI_FREE_DAILY_MESSAGES")]
    pub free_daily_messages: Option<u64>,
    /// Batas pesan per sesi; tak terisi jatuh ke bawaan domain di modul.
    #[env("AI_MAX_MESSAGES_PER_SESSION")]
    pub max_messages_per_session: Option<u64>,
}
